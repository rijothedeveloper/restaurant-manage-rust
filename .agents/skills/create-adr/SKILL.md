---
name: create-adr
description: Create a concise Architecture Decision Record for a significant technical decision, with a sequential identifier and an honest approval status.
argument-hint: "[decision to record]"
disable-model-invocation: true
---

# Create an ADR

Decision to record: $ARGUMENTS (if empty, ask which decision to record).

## First, decide whether an ADR is warranted

Write one only for a significant architectural decision: costly to reverse, cross-cutting, or a change to the technology direction. Do not write one for trivial implementation details, routine library usage or easily reversed minor choices. If it does not qualify, say so and stop.

## File

- Location: `docs/adr/`. Create the directory only when the first ADR is written.
- Name: `NNNN-short-title.md`, with a four-digit number one higher than the highest existing ADR, starting at `0001`. Never reuse a number.

## Content

Keep it to about one page:

```markdown
# ADR-NNNN: Title

- Date: YYYY-MM-DD
- Status: Proposed | Accepted | Rejected | Superseded | Deprecated
- Owner approval: Not yet approved | Approved by the owner on YYYY-MM-DD
- Supersedes: None | ADR-NNNN
- Superseded by: None | ADR-NNNN

## Context
## Decision drivers
## Alternatives considered
## Decision
## Consequences and tradeoffs
## Risks
## Related documents
```

## Rules

- A new ADR starts as Proposed. Set Accepted only when the owner has explicitly approved this decision in the conversation, and record that date. Never fabricate approval.
- Under alternatives, include the simplest option and say why it was or was not chosen.
- Preserve history. Never rewrite the decision of an Accepted ADR.
- To replace an Accepted ADR, write a new ADR with status Proposed and name the existing one under Supersedes. The existing ADR stays Accepted and authoritative while the replacement is evaluated.
- Only when the owner explicitly accepts the replacement, set the old ADR's status to Superseded and fill in its "Superseded by" field, so the two link both ways.
- If the replacement is rejected, mark it Rejected. The original stays Accepted and unchanged.
- Link to requirements and design documents instead of copying them.
