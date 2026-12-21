---
name: architecture-review
description: Perform an independent, read-only review of an architecture or technical design using the architecture-reviewer subagent, including an explicit overengineering check.
argument-hint: "[design document, ADR or directory to review]"
disable-model-invocation: true
---

# Architecture review

Target: $ARGUMENTS (if empty, review `docs/architecture/`; if nothing exists there, ask what to review).

This is a read-only review. Do not edit the design and do not approve it on the owner's behalf.

The target can be a file, a directory, or content supplied directly in the conversation, including a hypothetical example used for validation. For inline content, pass the text itself to the subagent and label it as supplied or hypothetical. Do not require a document or create a temporary file, and never treat a hypothetical example as a confirmed decision or a real project requirement.

## Steps

1. Read the design in scope, the requirements it is meant to satisfy, related ADRs, and the architecture boundaries in `AGENTS.md`.
2. Delegate an independent review to the `architecture-reviewer` subagent. Give it the exact file paths, or the inline content, and the requirements documents to check against.
3. Do your own check:
   - Does the architecture satisfy the business requirements, and nothing beyond them?
   - Technology choices.
   - Data ownership and module or service boundaries.
   - Security and tenant isolation.
   - Transaction and financial correctness, including idempotency.
   - Reliability and recovery.
   - Infrastructure and operating cost.
   - Technical assumptions that need research or a prototype. Check current official provider documentation where a claim matters.
   - Unnecessary complexity.
   - Can one person build, run and support this?
4. Consolidate. Merge duplicates, drop findings that do not hold up, and settle disagreements by checking the source documents.

## Report

Give the findings in the conversation, most severe first. For each: severity (Critical, High, Medium, Low, Advisory), defect or optional improvement, finding, evidence, impact and recommended resolution.

Always include:

- **Overengineering verdict:** is the design more complex than its confirmed requirements need? Name the specific simplifications you recommend.
- **Decisions for the owner.**

If there are no material findings, say so.

Do not modify the reviewed documents and do not create a review file. If the findings justify a permanent record, recommend one. Create it under `reviews/` only when the owner explicitly authorizes it, as a separate documentation action.
