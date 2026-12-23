# M1-04: Frontend shell and the menu page

Status: Draft. Awaiting the owner's approval. Not authorized for implementation.

| | |
|---|---|
| Depends on | M1-03 |
| Owner's decisions | P-7 approved. P-8 pending for this task. It is approved for M1-01, and on 2026-12-22 for the parts M1-18 and M1-03 use. Recorded in the plan's section 12. This task cannot be approved until P-8 is settled for the parts it uses |
| Checkpoint | B: the owner views a restaurant's menu in a browser |
| Estimate | Founder 8 hours. Codex about 3 hours of working time. Review about 1 hour, more for a correction round. The founder's hours already include approving the task and reading the review. Codex's and the review's time are not founder hours and are not added |

## Objective

Give the customer a page that shows the restaurant and its menu, served by the backend itself, and settle the few frontend conventions every later page uses.

## References

- [architecture](../docs/architecture/system-architecture.md): the frontend, and how it is served
- [interface design](../docs/api/interface-design.md): section 1, the error shape and `outcome`; C1 and C2
- [security design](../docs/security/security-and-operations.md): section E, scripts and framing
- [M1 implementation plan](../docs/planning/m1-implementation-plan.md): sections 3, 5 and 6

## Scope

- `frontend/`: one Vite project with React and TypeScript in strict mode. One entry point, for the ordering page. The order screen's entry point is added in M1-13.
- One small function for calling the backend. It understands the one error shape and the `outcome` field, and adds the header `X-LS-Request: 1` to every changing request.
- The page at `/o/{code}`: the location's name, whether it is open and the reason when it is not, its hours, and the menu by category, with each item's description, price, modifier groups and options, and a sold-out mark.
- Every price shown is the display text the backend sent. The browser calculates no money.
- The backend serves the built files, and answers `/o/{code}` with the page. `make run` builds the frontend first. `make dev` runs Vite's development server alongside the backend.
- Response headers on served pages: a content policy that allows only our own scripts and styles, and no framing by another site. The secure-transport header is not built in M1, because the application starts only as `local` (M1-01). It arrives with the first deployed environment.
- Plain, readable CSS that works on a phone-sized window. A not-found message for an unknown code, and a message when the backend cannot be reached.

## Out of scope

- The cart, checkout and confirmation. That is M1-10.
- The order screen. That is M1-13.
- A state library, a component library, a styling framework, a router library, analytics, fonts or scripts from another site.
- Embedding the built files into the binary. They are served from a directory.

## Database changes

None.

## Interface

No new request. The page uses C1 and C2.

## Acceptance criteria

- `make run` serves the menu page for a seeded restaurant at `/o/{code}`, and it shows what C1 and C2 return.
- A closed restaurant shows that it is closed and why. A sold-out item is visibly marked.
- The served page carries the content policy and the no-framing header, shown by a backend test. **Manual:** the browser's console shows no blocked or third-party request.
- An unknown code shows the not-found message. When a request fails because the backend cannot be reached, the page already open shows the cannot-reach message and does not go blank. Both are shown by component tests.
- `make check` runs the frontend's lint and tests as well as the backend's.

## Failure and concurrency scenarios

- The backend answers in the error shape: the page shows a plain message and the request identifier.
- The backend answers slowly: the page shows that it is loading, and does not send the request again on its own.

## Required tests

- Frontend unit tests: the menu renders from a fixture; a sold-out item; a closed notice; the error state; the calling function's handling of the error shape.
- Backend integration: the headers on a served page; `/o/{code}` returns the page.

## Verification

`make check`, then `make run` and open `localhost:<port>/o/<code>`.

**Manual, by the owner:** checkpoint B, in a desktop browser and in a phone-sized window, for both demonstration restaurants.

## Definition of done

The definition of done in the [M1 implementation plan](../docs/planning/m1-implementation-plan.md), section 11, applies in full.
