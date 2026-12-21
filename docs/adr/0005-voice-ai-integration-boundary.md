# ADR-0005: The voice AI integration boundary

- Date: 2026-12-20
- Status: Accepted
- Owner approval: Approved by the owner on 2026-12-20 (decision A-11). No voice or telephony provider is selected
- Supersedes: None
- Superseded by: None

## Context

Telephone ordering uses a managed voice AI. Two candidates are to be tested, and neither is chosen. The design must not wait for the choice, must not be shaped around one candidate, and must make it impossible for the AI to decide a price, a tax, availability, a payment outcome or the acceptance of an order.

## Decision drivers

- The AI can do only what the web checkout can do.
- A caller must not be able to steer the AI into another restaurant's data.
- The provider can be chosen, or changed, on evidence.
- Call audio and transcripts are not kept by default (X2).

## Alternatives considered

- **Building directly against one provider.** The simplest. Rejected: the provider is unselected, and the ordering rules would become entangled with its protocol.
- **A general provider abstraction framework.** Rejected as speculative.
- **Letting the AI hold menu prices and compose the order itself.** Rejected: it contradicts the rule that the AI never decides authoritative amounts.

## Decision

- **A small, fixed set of ordering operations** is offered to a voice AI. They are the operations the web checkout uses.
- **One thin adapter for each candidate** translates its protocol into those operations. At most two are written, and one is deleted after the choice.
- **The restaurant comes from the call, never from the AI.** The backend finds the restaurant and location from the number called and opens a call session. Every ordering operation must be authenticated, and bound to that session by a value the provider's platform attaches and the language model can neither read nor change. A call identifier alone is not authorization, and absent, stale or mismatched context is refused.
- **Without a call session, the AI gets no ordering operations.** A callback is never created against a guessed restaurant, and the approved behaviour for an unavailable service applies.
- **Privacy is configured explicitly.** Recording and conversation retention are turned off, never left to a provider's defaults, and the result is proved with synthetic test calls before any real customer call is authorized.
- **Tool traffic carries the minimum,** because a provider may log it.

## Consequences and tradeoffs

- The voice provider can be replaced by writing one adapter.
- The binding of an operation to its call, the time allowed for an operation, and the behaviour when a connection is lost are provider behaviour. They are proved in the voice evaluation, not assumed.
- If one shared assistant cannot bind operations to a restaurant safely, the fallback is one assistant and one secret for each restaurant, at more setup effort.

## Risks

- One candidate calls us over stateless HTTPS. The other needs a connection held for each call, and its behaviour on disconnection is not documented.
- Provider defaults do not match the privacy requirement. One provider records calls and retains conversations by default, and keeps tool response bodies in its logs even with retention off.
- **Revisit when** the voice evaluation is complete and a provider is selected.

## Related documents

- [System architecture](../architecture/system-architecture.md), "Voice AI and privacy"
- [MVP scope and delivery plan](../product/mvp-scope-and-delivery-plan.md), sections I1 and J2
- [Capabilities and requirements](../product/capabilities-and-requirements.md), D3, E10 and X2
