---
name: requirements-review
description: Perform a structured, read-only review of requirements documents using the requirements-analyst subagent, and consolidate findings for the owner.
argument-hint: "[file or directory to review]"
disable-model-invocation: true
---

# Requirements review

Target: $ARGUMENTS (if empty, review `docs/requirements/`; if nothing exists there, ask what to review).

This is a read-only review. Do not change requirements. Propose changes as findings.

The target can be a file, a directory, or content supplied directly in the conversation, including a hypothetical example used for validation. For inline content, pass the text itself to the subagent and label it as supplied or hypothetical. Do not require a document or create a temporary file, and never treat a hypothetical example as a confirmed decision or a real project requirement.

## Steps

1. Identify the documents in scope and read them, along with related owner decisions in `HANDOFF.md` and `docs/product/`.
2. Delegate an independent review to the `requirements-analyst` subagent. Give it the exact file paths, or the inline content, and any specific concerns.
3. Do your own check while it runs or afterward:
   - Completeness and internal consistency.
   - Missing business workflows.
   - Exceptional and failure scenarios.
   - Acceptance criteria and testability.
   - Dependencies, including external integrations.
   - Unnecessary MVP scope.
   - Conflicts with earlier owner decisions.
4. Consolidate. Merge duplicates, drop findings that do not hold up against the documents, and resolve disagreements between your view and the subagent's by checking the source text.

## Report

Give the findings in the conversation, most severe first. For each: severity (Critical, High, Medium, Low, Advisory), defect or optional improvement, finding, evidence, impact and recommended resolution.

Finish with a short list of decisions that need owner input. If there are no material findings, say so.

Do not modify the reviewed documents and do not create a review file. If the findings justify a permanent record, recommend one. Create it under `reviews/` only when the owner explicitly authorizes it, as a separate documentation action.
