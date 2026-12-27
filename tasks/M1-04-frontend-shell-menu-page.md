# M1-04: Frontend shell and the menu page

Status: Completed. Accepted by the owner on 2026-12-26, after checkpoint B. It was approved by the owner on 2026-12-25 and implemented by Codex within this scope, as amended by decisions 19 to 21. "Completion", at the end, records the outcome. Independently reviewed on 2026-12-24, against M1-18 and M1-03 as merged, and corrected with the owner's decisions of that day. The owner adopted a visual direction with the approval, which "Visual design" records.

| | |
|---|---|
| Runs | After M1-03 |
| Depends on | M1-03, completed and merged into `main` on 2026-12-24 |
| Branch | `task/M1-04-frontend-shell-menu-page` |
| Owner's decisions | P-7 approved. The parts of P-8 this task uses were approved on 2026-12-24 and are listed below. Decisions 1 to 13 on 2026-12-24, 14 to 18 with the approval on 2026-12-25, 19, a dependency amendment, on 2026-12-25, and 20 and 21, on the console criterion and the not-found state, on 2026-12-26 |
| Checkpoint | B: the owner views a restaurant's menu in a browser |
| Estimate | Founder 8 hours. Codex about 6 to 8 hours of working time, which the owner revised from 3 on 2026-12-24. Review about 2 hours, more for a correction round. Planning figures, not limits. Codex's and the review's time are not founder hours and are not added |

## Objective

Give the customer a page that shows the restaurant, its hours and its menu, served by the backend itself. It is the first page, and it settles the frontend's project, its tools and its place in the commands.

Nothing can be ordered from this page. It has no cart, checkout, payment or order placement. Those arrive in M1-10.

## References

- [architecture](../docs/architecture/system-architecture.md): the frontend, and how it is served
- [interface design](../docs/api/interface-design.md): section 1, "Errors" and "Fixed for the menu page"; "C1 and C2 in detail", which is the contract the page reads
- [security design](../docs/security/security-and-operations.md): section E, "The content policy in M1"
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): sections 2, 3, 5, 6, 9 and 11
- [M1-18](M1-18-http-foundation-and-reliability.md) and [M1-03](M1-03-menu-hours-public-menu.md), "Completion"

## The owner's decisions

Decided on 2026-12-24, after the independent pre-implementation review:

| # | Decision |
|---|---|
| 1 | **The page route checks the code's form and nothing else.** `GET /o/{code}` answers 404 for a code that is malformed or cannot be decoded, as C1 does. For any well-formed code it serves the page without looking the code up and without using the database |
| 2 | **The page and its files are outside every request limit in M1.** They read no database. The 120 a minute stays the limit on the public profile and menu |
| 3 | **The application starts with no built frontend.** The page and its files are then answered 404 |
| 4 | **`make dev` is deferred.** It is not built in this task. It is built when a task shows the need for it |
| 5 | **The changing-request header and `outcome` move to M1-10.** The calling function built here makes reading requests only |
| 6 | **`make check` installs, checks and builds the frontend:** `npm ci`, lint, the type check, the tests and the production build |
| 7 | **The two headers are exact:** `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` and `X-Frame-Options: DENY` |
| 8 | Estimates: 8 founder hours, and 6 to 8 hours of Codex's working time |
| 9 | **The verification rules of M1-18 and M1-03 apply to the backend half:** a refusal is tested beside a success, what the running program logs is shown on the built program, and a missing item in the report means the verification is incomplete |
| 10 | **The page's wording is provisional,** for the owner to change, as P-10 was |
| 11 | **What is fixed and what is Codex's to decide,** as in M1-18 and M1-03. Fixed: the architecture, the contract, the serving rules, the acceptance criteria, the feasibility checks, the stop conditions, the permitted files, and the required verification and demonstrations. Codex may choose equivalent implementation and test techniques within them, and reports them. No acceptance criterion and no existing protection is weakened |
| 12 | **The frontend quality requirements** under "Quality requirements" are part of the task |
| 13 | **Packages are installed with their install scripts turned off,** if feasibility check V1 passes that way. If it does not, Codex reports which package needs a script, and the owner decides |

Decided on 2026-12-25, with the approval:

| # | Decision |
|---|---|
| 14 | **The visual direction.** The owner adopted two mockups as the design direction, and "Visual design" describes them in words. They are references for arrangement, hierarchy and tone. This task's text, the approved contract and the real data govern wherever a mockup differs |
| 15 | **Hours.** Today's hours are always visible, and the week's hours open from them. Business hours and ordering hours are told apart. The next time ordering starts is visible on a phone and on a desktop |
| 16 | **The restaurant's identity stays when only the menu fails.** The identity, the availability and the hours remain, and the menu's place says that the menu could not be loaded |
| 17 | **Nothing is hardcoded and nothing is added.** No restaurant name, menu content, price or availability is written into the frontend. No new field is added to C1 or C2. No font service, no unapproved dependency, no cart, checkout or ordering |
| 18 | **Approval, 2026-12-25.** The owner approved this task, with decisions 1 to 17 and the details Claude Code proposed when applying the review: the setting's name and default, the files path, the statuses the two routes answer, the "Try again" control, an empty addition shown with no price, and the note on labels. Codex runs the seven feasibility checks, and implements only after they pass. All 86 earlier tests are preserved |

Decided on 2026-12-25, after feasibility check V1:

| # | Decision |
|---|---|
| 19 | **TypeScript is 6.0.3, not major version 7.** Feasibility check V1 met its stop condition: another major version of a listed package was needed. The owner approved TypeScript 6.0.3, with `typescript-eslint` 8.77.0 and ESLint 10.17.0 kept. No package is added and none is removed. TypeScript 7 can be reconsidered when `typescript-eslint` officially supports it. Every acceptance criterion, feasibility check and stop condition stands, and no further pre-implementation review is required. The result of V1 was reported to the owner by Codex, and Claude Code has not seen the run |

Decided on 2026-12-26, after runtime verification:

| # | Decision |
|---|---|
| 20 | **The console criterion is amended, narrowly.** A browser writes its own diagnostic to the console for an HTTP answer with an error status. The page's failure states are shown by exercising such answers on purpose, so the criterion as first written, "no failed request", could not hold while they were exercised. The console must stay free of unexpected errors and warnings. The only permitted messages are the browser's own HTTP diagnostics that correspond exactly to an API error scenario exercised on purpose, the expected 404 and 503 answers included. Each one must match the expected endpoint, method, status and scenario. Everything listed as prohibited under "Headers" stays prohibited. The page must show the correct state and recover where the scenario requires it. No console message is suppressed, no network diagnostic is hidden, no HTTP status is changed, and no existing test is weakened. This was the thirteenth acceptance criterion, which the verification report calls C13. The finding was reported to the owner from runtime verification, and Claude Code has not seen the report |
| 21 | **"Try again" belongs to the not-found state too, and a diagnostic is counted once for each attempt.** The independent review found that the wording table left the control off the not-found state while the acceptance criterion and the implementation give it one. The owner settled it: the not-found state has "Try again" where the address held a well-formed code. Both 404 scenarios of decision 20 permit their two diagnostics once for each attempt. **An attempt is the page's first load, or one retry that a person starts with "Try again".** A request the page sends again by itself is not an attempt and stays prohibited. Every other restriction on the console stands. No application code or test changes for this. **Clarified by the owner the same day, after the next review:** a whole-page attempt, which is the first load or "Try again" on the not-found, cannot-reach or error state, sends both requests, each once. "Try again" on the menu panel, where only the menu had failed, sends the menu request alone, once |

**The parts of P-8 this task uses,** approved on 2026-12-24: the page path `/o/{code}` and the files path `/assets/{*path}`; the two header values; the setting `FRONTEND_DIR`; and the provisional wording. The header `X-LS-Request` is not used by this task (decision 5).

## Scope

### The frontend project

- `frontend/`: one Vite project with React and TypeScript in strict mode. One entry point, for the ordering page. The order screen's entry point is added in M1-13.
- **It is written by hand,** from the packages the plan's section 6 lists for this task and nothing else: `react`, `react-dom`, `typescript` at 6.0.3 (decision 19), `vite`, `@vitejs/plugin-react`, `vitest`, `jsdom`, `@testing-library/react`, `@testing-library/dom`, `@types/react`, `@types/react-dom`, `eslint` at 10.17.0, `@eslint/js`, `typescript-eslint` at 8.77.0. A project template's other packages are not approved. That includes `globals`, `eslint-plugin-react-hooks`, `eslint-plugin-react-refresh`, `@types/node`, `@testing-library/jest-dom`, `@testing-library/user-event` and any process runner.
- The lock file is committed. Packages are installed with `npm ci` and never with `npm install`, which may rewrite the lock file. Codex creates the lock file once and reports how.
- Node's major version is pinned in the project, so that an install with another major version stops with a message.
- The build writes `frontend/dist/`, with the page as `index.html` and every other file under `assets/`. Addresses in the built page begin with `/assets/`. `frontend/node_modules/` and `frontend/dist/` are ignored by Git.
- No state library, component library, styling framework, CSS preprocessor, icon library, router library, analytics, web font, or anything loaded from another site.

### Serving

`tower-http` is added for this, with its file-serving and header features only.

| Request | Answer |
|---|---|
| `GET /o/{code}`, the code well formed | 200, `text/html; charset=utf-8`, the built `index.html`. No lookup and no database use, so it is answered while the database is unavailable |
| `GET /o/{code}`, the code malformed or not decodable, such as `Bad`, `%00` or `%FF` | 404 with `not_found`. One check of a code's form serves this route and C1 and C2 |
| `GET /assets/{*path}`, a file under the directory's `assets/` | 200, with the content type of its extension: a JavaScript type for a script, `text/css` for a stylesheet |
| `GET /assets/{*path}`: a missing file, a directory, a path that leaves the directory, a value that cannot be decoded | 404 with `not_found`. No redirect, and no failure line |
| Either route with no built file to serve | 404 with `not_found`, and no failure line |
| Any other method on either route, HEAD included | 404 with `not_found`, no `Allow` header, and no body for HEAD. Both routes are registered with `http::get` |
| Every other path, including `/`, `/index.html`, `/o`, `/o/{code}/`, `/assets` and `/favicon.ico` | Unchanged: 404, logged as `unmatched`. The router's fallback is not changed |

- **Statuses.** These two routes answer 200 or 404, or 304 to a conditional request. A `Range` header is ignored, so no partial or range-refused answer exists. No status reaches M1-18's request layer that its error table does not hold.
- **Headers.** Every 200 answer of the two routes carries both headers of decision 7, with exactly those values. No cache header is added in M1. The foundation's error answers are unchanged.
- **Limit.** Neither route is in the limited group (decision 2).
- **The log.** One `request` line for each request, with the route written as `/o/{code}` or `/assets/{*path}`. No public code, file name or path from the request appears in any line. No log event is added, and nothing is written at start about the directory.
- **The setting.** `FRONTEND_DIR`, the directory that holds the built files. Its default is `../frontend/dist`, which is where the build writes when the program runs from `backend/`, as `make run` and the tests run it. The application starts whether or not the directory exists. Its value is never logged and never printed, in any message.
- `http::router` and `start` keep their signatures. The request layer, the error table, the limiter, `http::get` and `http::PathValue` are not changed.

### The calling function

One small function reads from the backend, and the page uses nothing else to do it. It makes reading requests only (decision 5). It gives back the data, or one of three failures:

| Failure | When | What the page shows |
|---|---|---|
| Not found | 404 in the one error shape | The not-found state |
| Failed | Any other answer in the one error shape, such as 429, 500 or 503 | The error state, with the backend's `message` and its `request_id` |
| Cannot reach | The request never got an answer, or the answer is not JSON in a shape the page knows | The cannot-reach state |

It never sends a request again by itself, and it has no timer. A person sends again with the "Try again" control. The states in this table are for C1. A failure of C2 alone keeps the restaurant's identity, as "What the page does" says.

### What the page does

- It reads the code from its own address. An address that is not `/o/` and a well-formed code shows the not-found state and sends nothing.
- It sends C1 and C2 once each when it opens, and shows the loading state until C1 has answered.
- **When C1 fails,** the whole page shows that failure's state: not found, cannot reach or error. Nothing of a restaurant is shown. Each of the three has "Try again", which sends both requests again (decision 21).
- **When C1 succeeds and C2 fails** for any reason, the identity, the availability and the hours stay, and the menu's place shows the menu-unavailable panel (decision 16). Its "Try again" sends C2 again.
- It shows what the two answers hold, as the next table says. It works nothing out about money by itself, and the backend's flags are the only authority for whether the restaurant is open or taking orders.
- **Nothing about a restaurant is written into the frontend** (decision 17). Every name, price, label, hour and state on the page comes from the two answers.

| Shown | From | Rule |
|---|---|---|
| The location's name, as a small line above the restaurant's name | `location.name` | |
| The restaurant's name, as the page's heading and in the browser's title | `restaurant.name` | |
| The address and the telephone number | `location.address`, `.contact_number` | The number is written as `(202) 555-0103` when it is `+1` and ten digits, otherwise as sent, and can be tapped to call |
| Availability | `ordering` and `is_business_open` | One of the five states below, as a heading and one sentence |
| Today's hours | `hours`, `as_of`, `location.time_zone` | Always visible. The periods whose weekday is the weekday of `as_of` in the location's own time zone, never the device's. With none, "Closed today". When the location has no period at all, "No hours listed", and no week |
| The week's hours | `hours` | Opened from today's hours by one disclosure. Monday to Sunday, each day's periods or "Closed", with today's day marked and named as today |
| A period | `hours[]` | Its business hours in the 12-hour form. A period from 0 to 1440 is "Open 24 hours". A value of 1440 or more is that time followed by "next day", so 1500 is "1:00 AM next day". **Ordering hours are a second, quieter line, only where they differ:** "Orders until {stop}" when ordering starts with the business hours, otherwise "Orders {start} – {stop}" |
| The zone's label | `location.time_zone` | The zone's short general name from the platform's own formatter, such as CT. It follows the hours' headings and the next ordering time. It is never worked out by hand |
| Category links | `categories[].name` | One link for each category, which moves to it on the page. The link of the category in view may be marked as the current one |
| A category | `categories[]` | Its name as a heading, then its items in the order sent |
| An item | `items[]` | Its name and its price text on one line. With `has_sizes`, the price is preceded by "From". The description beneath, when not empty |
| A sold-out item | `is_sold_out` | A "Sold out" tag, first among the item's tags, and a quieter name and price. Never by colour alone |
| Dietary labels | `dietary_labels` | One tag for each, in the order sent, with the text as sent. A capital first letter may be given by style. No tag has an icon or a colour that depends on its text |
| An item's groups and options | `modifier_groups[]` | Inside one closed disclosure for the item, opened by the customer. It is named "Sizes and options", "Sizes" or "Options" by what the item has. Each group's name, how many may be chosen, and its options. **A size shows its full price text. Any other option shows its addition, such as `+$1.50`,** and shows no price when it adds nothing |
| The note on labels | Fixed | Shown once, under the menu |

Not shown in this task: `payment_options`, `notices`, `location.preparation_minutes`, `location.code` and `as_of`.

**Today, and a period that runs past midnight.** Today's hours are the periods that begin on today's calendar weekday in the location's zone. Shortly after midnight a period that began the day before may still be running, and the availability heading, which is the backend's answer, then says so. The week's list shows that period under the day it began. This is accepted for M1, because the business date is not in C1 and no field is added (decision 17).

**The five availability states.** The next ordering time, `ordering.next_opening_at`, is written in the location's own time zone, whatever zone the device is in: "today" when it falls on the date of `as_of` in that zone, otherwise the weekday's name.

| State | When | Heading and sentence (provisional) |
|---|---|---|
| Taking orders | `ordering.is_available` | "Open · Taking orders". "You can browse the full menu." |
| Open, not taking orders | Not available, `outside_hours`, `is_business_open` | "Open · Not taking orders". "Orders resume today at 5:00 PM CT." or "Orders resume {weekday} at {time} {zone}." |
| Closed | Not available, `outside_hours`, not `is_business_open` | "Closed". The same sentence |
| No hours | Not available, `no_hours` | "Not taking online orders". "Ordering hours are unavailable." |
| Another reason | Not available, with a reason this page does not know | "Not taking orders right now". No sentence. The interface may add a reason later, and the page must not fail on one |

**Other words** (provisional, decision 10).

| Where | Words |
|---|---|
| Loading | "Loading the menu…" |
| Not found | "We could not find this restaurant. Check the address and try again." |
| Cannot reach | "We cannot reach this restaurant's page right now. Check your connection and try again." |
| Error | "Something went wrong." Then the backend's message, and "Reference: {request_id}" |
| The menu alone failed | "Menu unavailable". "We couldn't load the menu. Please try again." Then "Reference: {request_id}" when the backend gave one |
| The control on not found, where the address held a well-formed code, and on the last three | "Try again" |
| An empty menu | "The menu is not available yet." |
| Hours | "Today's hours". "View all hours". "Weekly hours". "Closed". "Closed today". "Open 24 hours". "No hours listed". "next day". "Orders until {time}". "Orders {start} – {stop}" |
| How many may be chosen | "Choose 1". "Choose {n}". "Choose {least} to {most}". "Optional". "Up to {most}" |
| The note on labels | "Dietary labels come from the restaurant. They are not allergy advice." |

### Quality requirements

Each is part of the task (decisions 12 and 14).

- **Mobile first.** The base styles are for a phone. One column, readable at a width of 320 pixels with no sideways scrolling of the page. One wider layout, from about 900 pixels. The page declares its viewport.
- **A professional, restaurant-focused identity.** A dark band across the top holds the location's name, the restaurant's name as the largest text on the page, and the address and telephone number. The band holds no picture: the contract carries none until M3.
- **Intentional typography and spacing, in one light theme.** The restaurant's name and the category headings are set in the device's own serif face, and everything else in its own sans-serif face. No font is loaded from a service or shipped. A small fixed scale of sizes and spaces is held as CSS custom properties. One level-one heading, then categories and items in heading order. Text lines are kept to a readable length on a wide window.
- **The menu reads easily.** Category headings stand apart from items. A price is aligned to the far edge and never wraps away from its item's name. A description is quieter than a name.
- **Sold out and dietary labels are plain.** Tags, in words, still readable.
- **Hours and availability are plain.** The availability state is the first thing under the identity, in words. Business hours and ordering hours never share a line.
- **Categories are always within reach.** On a phone, one row of category links that scrolls sideways within itself. On a desktop, a list of them in the side column that stays in view while the menu scrolls.
- **Keyboard and contrast.** Every link, disclosure and control is reached with the Tab key in reading order, shows where the focus is, and is named for assistive technology. Text has a contrast of at least 4.5 to 1 with its background, quiet and sold-out text included, on the dark band as well. Codex reports each pair of colours and its ratio. The page declares its language. The loading state is announced as a status and a failure as an alert. Nothing moves or animates.
- **One pattern for states.** Loading, empty, not found, cannot reach, error and menu unavailable share one panel.
- **Text is text.** Everything a restaurant supplied is rendered as text and never interpreted as markup. The frontend never sets markup from a string, and the linter refuses it.
- **No money arithmetic.** A value in cents is never added, multiplied or formatted. The one use of a cents value is the comparison with zero that hides an empty addition.
- **Plain CSS and no design system** beyond the custom properties. The few small icons the page uses are drawn in the project's own source, are decorative, and are hidden from assistive technology.
- **Its own icon,** served from `/assets/`, so that a browser asks the backend for nothing it answers 404.

### Commands

| Command | From this task |
|---|---|
| `make run` | Installs the frontend's packages with `npm ci` when they are not installed, builds the frontend, and then starts the backend as before. A failed install or build stops the command before the backend starts |
| `make check` | First says, in a plain message, when Node is missing or is another major version. Then every existing step, unchanged and in the same order. Then, in `frontend/`: `npm ci`, lint, the type check, the tests and the production build. Any of them failing fails the gate |
| `make dev` | Not built (decision 4) |

`make check` still writes no tracked file. What it writes in `frontend/` is ignored by Git. The first `npm ci` reads the public package registry, and nothing else in this task uses a network beyond the local machine.

## Files this task may change

Nothing else that M1-01, M1-02, M1-18 or M1-03 created is changed.

| File | What may change |
|---|---|
| `frontend/` | New: the project, its lock file, its settings files, its source, its styles and its tests |
| `backend/tests/support/` | One new fixture directory with a small `index.html`, one script and one stylesheet under `assets/`. Backend tests serve it, and never `frontend/dist` |
| `backend/Cargo.toml`, `backend/Cargo.lock` | `tower-http`, which the plan's list allows, with its file-serving and header features. A feature of a crate already approved, where the report names it. Nothing else |
| `backend/src/config.rs` | The setting `FRONTEND_DIR`, and its test |
| `backend/src/http.rs` or `backend/src/http/` | The two routes and their headers. The check of a code's form may move so that the page route shares it, with unchanged behaviour |
| `backend/tests/foundation.rs`, `backend/tests/support/mod.rs`, new files under `backend/tests/` | New tests and new helpers only. No existing test, helper or assertion is changed, moved or removed |
| `dev/local.sh` | `run` and `check` only, as "Commands" says. The existing steps of `check` keep their order and their text |
| `.gitignore`, `.env.example` | The two ignored directories, and one line for the setting |

Not changed: `Makefile`, `backend/src/lib.rs`, `backend/src/main.rs`, `backend/src/db.rs`, `backend/src/menu/`, `backend/src/restaurants.rs`, `backend/examples/`, `backend/tests/isolation.rs` and `backend/tests/isolation/`, `backend/tests/menu.rs` and `backend/tests/menu/`, `backend/tests/support/examples.json`, `db/`, `backend/.sqlx/`, `dev/` other than `local.sh`, and the workflow file. `README.md` and `HANDOFF.md` are Claude Code's.

## Out of scope

- The cart, checkout, payment, order placement and the confirmation page. That is M1-10.
- The order screen. That is M1-13.
- `make dev`, a development server in the commands, and any cross-origin header in the backend.
- The header `X-LS-Request` and the handling of `outcome`. That is M1-10.
- Any other page route. Each later page adds its own route and its own header test: `/o/{code}/order` in M1-10 and `/screen` in M1-13.
- Embedding the built files into the binary. They are served from a directory.
- Cache headers, the secure-transport header and a dark theme. The first two arrive with the first deployed environment.
- A browser test runner.
- The workflow file. It stays uncommitted and unchanged. It will need Node before its first run, which is recorded as an observation.

## Database changes

None. No query changes, so `db/schema.sql` and `backend/.sqlx/` are unchanged.

## Interface

No new request. The page uses C1 and C2. The two served paths are in the interface design, section 1, "Fixed for the menu page".

## What later tasks rely on

| Task | What it uses from here |
|---|---|
| M1-10 | The project, the calling function, the states and the styles. It adds the changing-request header and the handling of `outcome` to the function, with their tests, and its own page route |
| M1-13 | The project and its tools. It adds a second entry point, its own page route and its own header test |

## Acceptance criteria

Each is shown by a test, unless it says Manual.

**Serving, on the built program with the fixture directory.**

- `GET /o/all-hours` is 200 with the fixture's `index.html` and `text/html; charset=utf-8`. So is a well-formed code that no restaurant has.
- The same request is 200 while the database refuses sessions, and writes no failure line.
- `GET /o/Bad`, `/o/%00` and `/o/%FF` are 404 with `not_found`.
- The script and the stylesheet that the fixture page names are each 200, with a JavaScript type and `text/css`.
- A missing file, the directory `/assets/`, a path that leaves the directory and `/assets/%FF` are each 404 with `not_found`, with no redirect and no failure line.
- HEAD and POST on each route are 404 with no `Allow` header, and HEAD has no body.
- A request with a `Range` header is answered 200 in full.
- `/`, `/index.html`, `/o` and `/favicon.ico` are 404, logged as `unmatched`.
- With `FRONTEND_DIR` naming a directory that does not exist, the program starts, `/health` is 200, and the page and a file are 404 with no failure line.
- With a request limit of 1, two page requests and two file requests are 200, the next C1 is 200 and the one after it is 429.
- Every request above has exactly one `request` line with its identifier. The route is `/o/{code}` or `/assets/{*path}` for the two routes. No code, file name or directory appears in the output.

**Headers.**

- Every 200 answer of the two routes carries `Content-Security-Policy` and `X-Frame-Options` with exactly the values of decision 7. The test compares whole values.
- **Manual, amended by decisions 20 and 21:** under `make run`, the browser's console holds no unexpected error or warning.
  - **Permitted, and nothing else:** the browser's own diagnostic for an API answer with an error status, where that answer is the one a scenario exercises on purpose. Each permitted message is matched in the report to its endpoint, its method, its status and its scenario, as the table below lists them. A message that matches no row is unexpected.
  - **Prohibited, as before:** an unexpected HTTP failure; a JavaScript exception; an error or warning written by the application; a warning from React; an unhandled promise rejection; a violation of the content policy or of a cross-origin rule; a missing file of the frontend, its icon included; and a request to another site.
  - **With each permitted message,** the page shows the state the scenario expects, and recovers where the scenario says so.
  - **Not allowed as a way to meet this:** suppressing a console message, hiding a network diagnostic, changing an HTTP status, or weakening an existing test.

| Scenario exercised on purpose | Expected diagnostics, each a `GET` | What the page shows |
|---|---|---|
| `/o/annex`, a location that is not active | `/api/v1/o/annex` 404 and `/api/v1/o/annex/menu` 404, once for each attempt | The not-found state, with "Try again" |
| `/o/no-such-place`, a well-formed code no restaurant has | `/api/v1/o/no-such-place` 404 and `/api/v1/o/no-such-place/menu` 404, once for each attempt | The not-found state, with "Try again" |
| A seeded page opened, or "Try again" used, while the database is down | `/api/v1/o/{code}` 503 and `/api/v1/o/{code}/menu` 503, once for each attempt | The error state, with the backend's message and reference. After `make db-up`, "Try again" shows the menu, and that attempt adds no diagnostic |

**An attempt** is the page's first load, or one retry that a person starts with "Try again" (decision 21).

- **A whole-page attempt** is the first load, or "Try again" on the not-found, cannot-reach or error state. It sends each of the two requests once.
- **A menu-only retry** is "Try again" on the menu panel, where the profile had answered and only the menu failed. It sends the menu request alone, once.
- **A request the page sends again by itself is not an attempt.** It is a duplicate automatic request, and both it and its diagnostic stay prohibited.

A seeded page that loads normally, `/o/all-hours`, `/o/night-owl` and `/o/closed-cafe`, permits no message at all.

**The setting.**

- A missing `FRONTEND_DIR` takes its default. Its value appears in no message when another setting is refused.

**The page, by component tests that render the five approved examples in `backend/tests/support/examples.json`.** Nothing in the frontend's own source names a restaurant, an item or a price: the tests' expectations come from the examples.

- Example 1 shows the location's and the restaurant's names, the address, the telephone number, the taking-orders state with its sentence, "Open 24 hours" as today's hours, and the zone's label for Los Angeles.
- Example 2 shows "Open · Not taking orders" and "Orders resume today at 5:00 PM CT." Today's hours are Wednesday's two periods, each with its business hours and, on its own line, "Orders until 2:00 PM" and "Orders until 9:30 PM".
- Example 3 shows "Closed" and "Orders resume Tuesday at 5:00 PM CT.", and "Closed today" as today's hours.
- Examples 2 and 3 hold when the machine's own time zone is not the location's.
- In example 2 the week's hours, once opened, show Monday as "Closed", Friday as "5:00 PM – 1:00 AM next day" with "Orders until 12:30 AM next day", and Wednesday marked as today.
- Example 4 shows "Not taking online orders", its sentence, "No hours listed", and no week.
- A reason the page does not know shows the fifth state, and the page does not fail.
- Example 5 shows both categories and their links, each item's name and price text, "From" on Masala Dosa and Mango Lassi and not on Plain Dosa, and the dietary labels with their text as sent.
- Plain Dosa shows "Sold out". Masala Chai does not.
- Masala Dosa's disclosure is named "Sizes and options" and holds its four groups, with "Choose 1" on Size, Filling and Spice level and "Up to 2" on Extras. Large shows `$11.99`, Paneer `+$1.50`, and Mild no price. Mango Lassi's is named "Sizes". Plain Dosa has none.
- With a fixture whose price text deliberately differs from its cents, only the text appears.
- With a fixture whose item name and description hold markup, the markup appears as text and creates no element.
- With no category, the empty state appears.
- While C1 is pending, the loading state appears, and each of C1 and C2 has been sent exactly once.
- A 404 from C1 shows the not-found state. A 503 from C1 shows the error state with the backend's message and the request identifier. A C1 that gets no answer shows the cannot-reach state, and the page is not blank. None of the three shows a restaurant's name. In each of the three, the not-found state included, "Try again" sends both requests once more.
- **With C1 answered and C2 failed,** by a 503 and by no answer, the restaurant's name, the availability and today's hours are shown, the menu's place shows "Menu unavailable", and "Try again" sends C2 once more and then shows the menu.
- An address that is not a well-formed code shows the not-found state and sends nothing.
- Every state, the links, the disclosures and the controls are found by their role and name, as a person using a keyboard or a screen reader finds them.

**Quality.**

- **Manual, by Codex and then by the owner:** at 320 pixels wide and at a desktop width, nothing scrolls sideways and nothing overlaps; every link, disclosure and control is reached with Tab and shows its focus. The report lists each pair of colours with its contrast.
- The linter refuses markup set from a string.

**Commands and the gate.**

- From a clean checkout with the documented tools, `make check` passes, and `make run` builds the frontend and serves the page.
- `make check` runs `npm ci`, lint, the type check, the tests and the build, and fails when any of them fails.
- With Node missing or of another major version, `make check` stops with a plain message.
- After `make check`, `git status` shows no change, and `db/schema.sql` and `backend/.sqlx/` are byte for byte as they were.
- `frontend/package.json` names no package outside the list above.

**Earlier work.**

- All 86 tests of M1-01, M1-02, M1-18 and M1-03 are present by name and pass, with no assertion changed.
- `Makefile` is unchanged.

## Failure and concurrency scenarios

- The backend answers in the error shape: the page shows the error state, with the message and the request identifier.
- The backend answers slowly: the page shows that it is loading, and does not send the request again by itself.
- C1 succeeds and C2 fails: the restaurant's identity, availability and hours stay, and the menu's place says the menu is unavailable.
- C1 fails, whatever C2 answers: the page shows one failure state and nothing of a restaurant.
- The database is unavailable: the page itself still loads, and then shows the error state from C1's 503.
- The built files are missing: the application starts and is healthy, and the page is 404.
- A caller sends HEAD, POST or a `Range` header to a served path: 404, 404 and 200, with no failure line.

## Feasibility checks

Codex runs these before implementing, in disposable projects outside the repository, and removes them afterwards. A check that meets its stop condition stops the work and is reported. Codex ran all seven before implementing. V1 met its stop condition and was settled by decision 19. "Completion" records what each found.

| # | Experiment | Expected | Stop if |
|---|---|---|---|
| V1 | A project with only the listed packages and a lock file: `npm ci`, the strict type check, lint, one component test, and the build. Then the same with install scripts turned off | All pass, with no unmet peer dependency and no other package in `package.json` | A package outside the list, or another major version, is needed. If only the run without install scripts fails, decision 13 applies and the work continues. **Met on 2026-12-25 for TypeScript's major version, and settled by decision 19.** The check is run with TypeScript 6.0.3, `typescript-eslint` 8.77.0 and ESLint 10.17.0, and its stop condition is unchanged |
| V2 | Read the built page and its files, and open it at a nested address under the two headers | Only files of this site under `/assets/`. No inline script or style, and no `data:` address. The console is clean | The build needs a looser policy |
| V3 | The two routes on `tower-http`, inside a copy of the existing router's layers: GET, HEAD and POST on each; a missing file; `/assets` and `/assets/`; an encoded `..`; `%FF`; a `Range` request; a conditional request | GET is 200 with the right content type. The rest are as "Serving" says, with no `Allow`, no redirect and no failure line, and the `request` line shows the pattern | Any case needs a new row in the error table or a change to M1-18's request layer |
| V4 | Start the program with a cleared environment from `backend/`, with the directory absent and then present | It starts both ways, and the default names the same place under `cargo test` and `make run` | The start depends on the directory |
| V5 | A component test that reads `backend/tests/support/examples.json` under strict TypeScript | It reads and type-checks with the listed packages | It needs an unlisted package, or moving the file |
| V6 | Write `2026-12-23T23:00:00Z` for `America/Chicago` with the platform's own formatter, with the machine in another zone: the time, the weekday and the zone's short general name | The same text on every run, with the label CT | The text depends on the machine's zone, or the label needs a table written by hand |
| V7 | A component test of "no repeat request", with and without React's strict mode | A stated, stable count of sends | The count cannot be made the same on every run |

## Required tests

- **Frontend unit and component tests:** the calling function's three failures and its success; the code read from the address; each row of "The page" above; the hours' text for an ordinary period, a period past midnight, all day and no period; the count of how many may be chosen.
- **Backend, on the built program:** each row of "Serving", "Headers" and "The setting" above, each refusal beside a success.
- `make check`, which runs both.

## Verification

`make db-up && make migrate && make seed && make check`, then `make run`. Then by hand, with `curl -i`: `/o/all-hours`, the script and the stylesheet the page names, `/o/Bad`, a missing file under `/assets/`, and HEAD on the page, with the program's own log lines for those requests.

**The report must hold all of this. A missing item means the verification is incomplete, not that it passed.**

- The exact commands and their real output, with every secret replaced by `[redacted]`.
- Every test by name with its result, and the totals, for the backend and for the frontend.
- What each of the seven feasibility checks found, with its evidence, and whether install scripts are off.
- Each equivalent technique Codex chose, described (decision 11).
- The responses and the log lines seen by hand.
- For each address of checkpoint B, every message in the browser's console, with each permitted one matched to its endpoint, method, status and scenario (decision 20), and a statement that there was no other.
- The built page's own text, showing no inline script or style and no address of another site.
- The packages in `frontend/package.json`, with their versions.
- Each pair of colours and its contrast, and what was seen at 320 pixels and at a desktop width.
- The demonstrations of "Definition of done".
- The comparison of every changed earlier file with the last commit.
- What was left behind: no test database, no running program, and `git status` after `make check`.

**Manual, by the owner: checkpoint B.** After `make run`, in a desktop browser and in a phone-sized window:

| Address | What to see |
|---|---|
| `/o/all-hours` | The taking-orders state, "Open 24 hours" as today's hours and on each day of the week once opened, three categories |
| `/o/night-owl` | Today's hours for the day in Chicago, the week's hours with Friday and Saturday ending "next day", and ordering hours on their own lines. Its state depends on the hour |
| `/o/closed-cafe` | "Not taking online orders", "No hours listed", Plain Dosa marked sold out, and Masala Dosa's sizes at full prices with its additions |
| `/o/annex` and `/o/no-such-place` | The not-found state |
| Any of them, after `make db-down` | The page loads and shows the error state. After `make db-up`, "Try again" shows the menu |

On the three seeded pages the browser's console holds no message. On the not-found addresses and during the outage it holds only the diagnostics that decision 20 permits for that scenario, which the table under "Headers" lists, and nothing else.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full. In addition, each of these is shown once, described in the report, and not committed:

- **The header test fails** when the content policy is removed, and when it is loosened to allow any source.
- **The method test fails** when HEAD on the page is answered 200.
- **The form test fails** when the check of the code's form is removed from the page route.
- **The limit test fails** when the page route joins the limited group.
- **The money test fails** when a price is written from its cents.
- **The time test fails** when the next opening is written in the machine's zone.
- **The sold-out test fails** when the mark is dropped.
- **The identity test fails** when a failed menu request replaces the whole page.
- **The today test fails** when today's weekday is taken from the machine's zone.
- **The text test fails** when an item's name is interpreted as markup.
- **`make check` fails** for a lint error, a type error, a failing frontend test and a build error, one run each.

## Visual design

The owner adopted two mockups as the design direction on 2026-12-25 (decision 14). They are not in the repository. This section says in words what they show, and it is what Codex builds from. Exact sizes and colours are Codex's, within "Quality requirements". The mockups used one seeded restaurant as their sample. Nothing in them is a value to write into the frontend.

**Tone.** A calm, professional restaurant page in one light theme. A deep, dark blue band for the identity, with light text. A warm off-white page. Dark blue-grey text. A teal for links, disclosures and the "Try again" control. Soft tinted panels for the availability states: green for taking orders, amber for open and not taking orders, and a cool grey for closed and for no hours, each with a small round mark beside its heading. A soft red tag for "Sold out", and soft green tags for dietary labels.

**The identity band.** Across the full width at the top. The location's name as a small, spaced, upper-case line, which is a style and not a change to the text. The restaurant's name beneath it, large, in the serif face. Then the address and the telephone number, each with a small icon, the number underlined as a link. The mockups drew a night scene in this band for their sample restaurant. That picture is not built: no field supplies one, and nothing about a restaurant is hardcoded.

**Phone, about 390 pixels wide in the mockup and sound down to 320. One column, top to bottom.**

1. The identity band.
2. The availability panel: its heading, and the sentence with the next ordering time.
3. "Today's hours", with the zone's label, and "View all hours" at the far edge of the same line. Each of today's periods is one row: business hours at the near edge, and its "Orders until" line at the far edge. Opening "View all hours" shows the week.
4. The category links, as one row of rounded pills that scrolls sideways within itself. The current category's pill is filled.
5. The menu. Each category's name as a serif heading with a rule beneath it. Each item: its name in a strong weight with its price at the far edge, "From" quieter than the amount; the description; the tags; and the disclosure link with a small chevron. Items are separated by a hairline. A sold-out item's name and price are quieter.
6. The note on labels, with a small information icon.

**Desktop, about 1040 pixels wide in the mockup, from about 900.** The identity band across the top. Beneath it, two columns on the page's surface. The narrow column holds the availability panel, today's hours with "View all hours" beneath them, and, under the small heading "Menu", the category links as a list with the current one tinted. It stays in view while the menu scrolls. The wide column holds the menu, as on a phone with more room, and the note on labels at its foot.

**The week's hours, opened.** A heading "Weekly hours" with the zone's label. One row for each day, Monday to Sunday, with the day's short name at the near edge. Each period's business hours in a strong weight, and its "Orders until" line beneath, quieter. A day with two periods shows both. Today's row is tinted, with its day name in the teal. A period past midnight ends "next day".

**Sizes and options, opened.** Each group is a block with a hairline above it: the group's name in a strong weight, and how many may be chosen at the far edge, quieter. Beneath, one row for each option, with its price at the far edge: a full price for a size, a plus sign for an addition, and nothing for an option that adds nothing.

**States.** The whole-page states, loading, not found, cannot reach and error, use one centred panel on the page's surface: a short heading, one sentence, and "Try again" where it applies, with no identity band's content. When only the menu fails, the identity band, the availability panel and the hours stay as they are, and the menu's place holds the panel "Menu unavailable" with its sentence and the "Try again" control, which is a filled teal button with a small icon.

## The backend's fixture page

The backend's fixture page is not the built page. It is a few lines that name one script and one stylesheet under `/assets/`, so that the backend's tests need no Node and prove the serving rules by themselves. That the real build loads under the two headers is shown by V2, by the report's copy of the built page, and by checkpoint B.

## How this task moves

As the plan's section 11 sets out, and with the owner's existing review, verification and closing procedures. The owner approved this task by itself on 2026-12-25. Codex checks feasibility, implements on the branch above and reports. Claude Code reviews the changes and the evidence. The owner does checkpoint B and accepts. With the owner's authorization the branch is pushed, a pull request is opened and merged into `main`, and the task is closed.

## Completion

**Completed, and accepted by the owner, on 2026-12-26,** after the owner did checkpoint B and was satisfied with the page. This section records the outcome. When the task was closed, nothing above it was changed except the status line and one sentence under "Feasibility checks" that said no check had been run.

- **Specification commits:** `73d8fa64965f96606bc0f55babe9edc339bef6d2`, "docs: approve M1-04 frontend shell and menu page specification"; `3a9ec82946d8f1858801348dcfcd7852342d6306`, "docs: amend M1-04 TypeScript dependency to 6.0.3"; and `5e89f8cb6b99b47ab0c162b5e26dd9250acae374`, "docs: amend M1-04 console criterion and retry rules (decisions 20 and 21)". The first two were committed on `main` locally and are published with this task's branch.
- **Implementation commit:** `a3d36527ad28599ad954790f7210ad4dbea2dfff`, "feat: add the frontend shell and the public menu page (M1-04)", on the branch `task/M1-04-frontend-shell-menu-page`. Thirty paths: 21 new files and 9 changed files. This is the commit that was verified.
- **What was built.** `frontend/` holds the project: `src/api.ts` for the calling function and the checks of what the backend sent, `src/App.tsx` for the page and its states, `src/hours.tsx` and `src/menu.tsx` for the two halves of the page, and `src/style.css`. `backend/src/http/files.rs` holds the two routes. The setting is `FRONTEND_DIR`. `tower-http` 0.7.1 is the one new crate, with its file and header features, and `tokio` gained its file feature.
- **Closure commit and merge,** recorded on 2026-12-26 after the merge: `a9f9078a2bddc090047946348e558c0cfe54653e`, "docs: close M1-04, record owner acceptance and verification". With the owner's authorization the branch was pushed and pull request 3 was opened into `main`. The owner merged it on 2026-12-26 as merge commit `5d6e83b79e363aa25c61f127330d75d0c0053760`, which keeps the five commits. The merge commit's content is identical to the closure commit's. No workflow ran and no tag was added.
- **Checkpoint B:** done by the owner on 2026-12-26.
- **Independent review:** Claude Code's static reviews with the `architecture-reviewer`, on 2026-12-26. The first found one required finding, R1, of Low severity: the criterion that the linter refuses markup set from a string had no test. Codex added `frontend/tests/eslint.test.ts`, which runs the project's own ESLint configuration on short snippets, and a recheck closed it. Codex also extended the price test to a size and an addition. Reviews after decisions 20 and 21 found no required finding. Four optional findings are deferred and are listed below. The committed files are byte for byte the ones reviewed. The review report is not kept in the repository.
- **Runtime verification by Codex, 2026-12-26:** on a copy of the reviewed files, with its own database. `make db-up`, `make migrate`, `make seed` and `make check` passed, the gate twice, each time with 92 backend tests (27 in the library, 40 in the foundation tests, 13 in the isolation tests and 12 in the menu tests) and 30 frontend tests in two files, none failed, ignored or skipped. All 86 tests inherited from M1-01, M1-02, M1-18 and M1-03 passed by name. Of the 41 acceptance criteria, 40 passed and the one about a clean checkout was left to closure. In Chrome 157 at widths of 320 and 1080 pixels, twenty attempts gave no message on the three seeded pages and on recovery, and exactly the permitted diagnostics elsewhere: sixteen for 404 and eight for 503. All 16 pairs of text and background colours are above 4.5 to 1, the lowest 5.45. The report is kept outside the repository.
- **Clean checkout by Claude Code, 2026-12-26:** in an export of the implementation commit, with its own database, volume and ports and a build from nothing. All 80 build inputs were first compared with what Codex verified, and were identical. `make db-up`, `make migrate`, `make seed` and `make check` then passed, with the same 92 backend and 30 frontend tests by name. `npm ci` installed 178 packages from the local cache with no network. The seed wrote 105 rows. The schema snapshot and the twelve query metadata files were byte for byte the same after `make migrate` and after `make check`. Through `make run`, which built the frontend first, the page, its script, its stylesheet and its icon answered 200 with both headers at their exact values and the bytes of the built files, and a malformed code, a missing file and HEAD answered 404. The built page holds no inline script or style and no address of another site. In a browser, the three seeded pages loaded with no console message and no sideways scrolling, at 1024 and at 320 pixels. At 1024 pixels, `/o/annex` and `/o/no-such-place` showed the not-found state with two 404 diagnostics for each attempt, the first load and one "Try again"; with the database stopped the page still loaded and showed the error state with the backend's message and reference, with two 503 diagnostics for each of two attempts; and after the database was started again, "Try again" showed the menu with no new diagnostic and no restart. At 320 pixels `/o/annex` was loaded once, with its two 404 diagnostics. The page's own network record held the page, its two files and the two requests of each attempt, and nothing else. In the program's log every request had exactly one `request` line, with the route as its pattern, every 5xx answer had exactly one failure line, and no public code, file name or connection text appeared. No test database or application session was left. The temporary database and the export were removed.
- **The 15 deliberate faults were not repeated in the clean checkout,** by the owner's decision, because the committed inputs are identical to the ones Codex ran them on.

### The runtime finding behind decisions 20 and 21

Codex's first runtime verification failed on one point. The manual criterion asked for a console with no failed request, and a browser writes its own diagnostic for every answer with an error status, so the not-found and outage scenarios could not be exercised without one. The owner settled it with decision 20, which permits exactly those diagnostics and nothing else, and decision 21, which gives the not-found state its "Try again" and counts a diagnostic once for each attempt. No application code or test changed for either, and nothing was suppressed.

### What the seven feasibility checks found

As Codex reported them. They were run before implementation, in disposable projects that were then removed. The final verification repeated the substance of each.

| # | Found |
|---|---|
| V1 | With TypeScript at major version 7 the check met its stop condition, as it was reported to the owner. With TypeScript 6.0.3, `typescript-eslint` 8.77.0 and ESLint 10.17.0 (decision 19), `npm ci`, the type check, lint, a component test and the build passed, with no unmet peer dependency and no other package. They passed again with install scripts turned off, so decision 13 holds |
| V2 | The built page loaded at a nested address under the two headers, with an empty console and only this site's files under `/assets/` |
| V3 | The first probe answered the page without a character set and left an empty tail under `/assets/` unmatched. Setting the character set and routing the bare directory to the wildcard fixed both. GET, HEAD, POST, a missing file, an encoded `..`, `%FF`, a `Range` request and a conditional request then behaved as "Serving" says, with no change to M1-18's request layer or error table |
| V4 | The program started with the directory absent and present, and the default named the same place under `cargo test` and `make run` |
| V5 | A component test read `backend/tests/support/examples.json` under strict TypeScript with the listed packages |
| V6 | The platform's formatter wrote "Wednesday, 5:00 PM CT" for `America/Chicago` with the machine in three other zones |
| V7 | One send for each request with React's strict mode off and on, on repeated runs |

### The definition-of-done demonstrations

Each was shown in a disposable copy with one change, and was not committed. Codex's report holds the 15 failing runs.

- **The header test failed** with the content policy removed, and with it loosened to any source.
- **The method test failed** with HEAD on the page answered 200.
- **The form test failed** with the check of the code's form removed: a malformed code was answered 200.
- **The limit test failed** with the page inside the limited group: 429 where 200 is meant.
- **The money test failed** with a price written from its cents, for the item, and in further runs for a size and for an addition.
- **The time test and the today test failed** with the machine's zone used for the next opening and for today's weekday.
- **The sold-out test failed** with the mark dropped.
- **The identity test failed** with a failed menu request replacing the whole page.
- **The text test failed** with an item's name interpreted as markup, and the linter refused it.
- **`make check` failed** for a lint error, a type error, a failing frontend test and a build error, each at its own step. It also stopped with the plain message when Node was missing and when it was another major version.

### Equivalent techniques, under decision 11

Codex described each in its report. Built files are served one at a time by the file service from a canonical path inside the directory, with `Range` and a failing precondition removed from the request, so that no status outside the error table can arise. One rewrite of exactly `/assets/` to `/assets//` keeps that address under the route's pattern in the log. Backend tests serve three small fixture files. The component starts both requests together, uses a counter of attempts to avoid a second send under strict mode and to drop a late menu answer, and writes the restaurant's times with the platform's formatter. The frontend's tests run in the zone `Asia/Tokyo` and assert that it differs from the restaurant's. The linter is run inside a test on in-memory snippets. The build never inlines a file, so that no `data:` address appears.

### What this task fixes for later tasks

- A page is a registered GET route in `backend/src/http/files.rs`, through `http::get`, outside the limited group, with both headers on its 200 answers. Each later page adds its own route and its own header test.
- The content policy allows this site's own files only. A later page may not use an inline script, an inline style, a `data:` address or anything loaded from another site without a decision.
- The frontend reads the backend through `read` in `frontend/src/api.ts`, which answers with the data or one of not found, failed or cannot reach. M1-10 adds changing requests, the header `X-LS-Request` and the handling of `outcome` to it.
- `make check` needs Node 26. It installs from the lock file with `npm ci`, with install scripts turned off. A new package needs the owner's approval and a new lock file.
- The backend's tests never depend on the frontend's build: they serve `backend/tests/support/site/`.

### Observations carried forward

None of these changes this task's scope or its acceptance. The identifiers are those of the last review. The owner deferred the four findings on 2026-12-26.

| Item | Observation | What happens with it |
|---|---|---|
| O1 | The test of a malformed address does not assert that "Try again" is absent | When retry or address handling next changes |
| O2 | No test moves a clock forward to show that nothing is sent again by itself. The code holds no timer | When a timer or an automatic retry is introduced |
| O3 | The linter's markup rule does not cover the string forms `['innerHTML']`, `['outerHTML']` and `['insertAdjacentHTML']` | When lint coverage is next extended |
| O4 | One rewriting layer in the router exists to log `/assets/` under the route's pattern | Only if the owner changes that log convention |
| `/favicon.ico` | The page names its own icon under `/assets/`, and it is served. The desktop application's built-in browser still asked for `/favicon.ico` on later navigations, which is answered 404 and logged as `unmatched`. It wrote no console message, and it is not in the page's own network record. Codex's Chrome run made no such request | To be looked at in M1-10, which next changes the page, or with the first deployed environment |
| Cache headers | The served files carry a modification time and an entity tag and no cache header, so a browser may show a page it kept from before a rebuild | With the first deployed environment, as "Out of scope" says |
| `Accept-Ranges` | The file service still announces byte ranges, while a `Range` header is ignored and answered 200 in full | Nothing planned. It is permitted |
| The oldest browser | The zone's label uses the formatter's short general name. A browser without it would fail while rendering the hours. No oldest supported browser is stated | When browser support is decided, before real customers |
| Today after midnight | Today's hours are the calendar day's periods in the restaurant's zone, as the task states | If the business date is ever added to C1 |
| The workflow file | The uncommitted checks workflow has no Node step, so `make check` would fail there | Before its first run, if the owner ever authorizes GitHub Actions |
| The mockups | The two mockups the owner adopted are not in the repository. "Visual design" describes them in words | Nothing planned |
| Verified locally only | Everything here ran on the founder's computer, in desktop browsers at two widths, not on a telephone | When a cloud environment exists, and at the device tests |
