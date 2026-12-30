# Runtime evidence for Claude

## What to verify when applicable

Use the task's scope and current project rules. These examples do not add requirements or authorize work outside the task.

- For a database foundation run, verify empty migration, setup and the documented commands in sequence. Where required, run `make db-up`, `make migrate`, `make prepare`, `make seed` and `make check` separately. Repeat relevant generators and seeds, compare snapshot and metadata bytes, and verify actual seeded rows, identifiers and counts. Test missing and stale query metadata separately, prior to regeneration. When version-header exclusions apply, demonstrate that version-only edits pass without writes while a real schema difference fails.
- For restaurant isolation, show the actual role, context and result for permitted and refused operations. Match exact error codes or zero-row outcomes to the task and include same-restaurant positive controls. Check effective privileges, policies, resolver access, cross-restaurant references, constraint boundaries and cleanup of test grants. Where required prove pool identity across context changes, failures, rollback, dropped and cancelled operations. Record whether each connection was reused or replaced and what was visible afterward.
- For service behaviour, exercise the real local listener and the named success, refusal, outage, deadline and recovery cases. Compare inherited tests to the accepted base for removed or weakened assertions. Test outages only in an owned disposable instance. Distinguish a successful offline build from a command that needs a live database.
- For other work derive tests directly from the contract, including relevant ordering, pricing, authorization, retry, idempotency, accessibility and failure behaviour. Use only permitted fixtures and local substitutes. Label any external or owner-only check that remains outstanding.

## Write one self-contained Markdown report

Use `~/Documents/LogicShades-Verification/<ID>-final-runtime.md` under the current user's home. Resolve the absolute location before writing. Create the private directory when necessary. Never use the checkout, follow symlinks, or overwrite an unrelated file. Keep existing reports intact until a new report is ready. When replacing this task's earlier report, preserve a private timestamped copy, detect concurrent changes, and replace atomically using a private file in the same directory. If the destination cannot be used safely, report that fact and provide redacted evidence in chat. Never imply that an old file is the new result.

Start with the following fields. Substitute actual values and keep the header unambiguous.

```text
<!-- logicshades-runtime-verification-v2 -->
Task: <ID>
Branch: <exact branch>
HEAD: <full commit hash, the base of the candidate>
Base tree: <tree of that commit>
Candidate tree: <tree of the verified candidate>
Export check tree: <tree read back from the export, equal to the candidate tree>
Verdict: <PASS | FAIL | INCOMPLETE>
Mode: runtime
Static review: reviews/<ID>-review.md
Review type: <Full | Recheck>
Review SHA-256: <digest of the static report>
Run: <start and end timestamps with time zone>
```

These lines are the header: the first lines of the file, before any blank line. Each field appears once in the header, and the three trees are the values `candidate-tree.sh` printed. The script's output, which section 1 holds in full, repeats some of these names: it must agree with the header, value for value, and a report in which they differ is unusable. A report without a candidate tree and an equal export check tree cannot support acceptance or closure.

Include these sections in order.

1. **Summary and candidate identity.** State the environment, the task's status and that the run used an export of the candidate tree, not a checkout of a commit. Include the whole output of `candidate-tree.sh` in one fenced block: the review's digest, the base, the three trees, the counts of candidate files and of reviewed paths outside the candidate, and the changes from base with their modes. That block is the manifest of what was verified: every added, modified, deleted and renamed file, with a rename shown as a deletion and an addition. Add the SHA-256 of each candidate file, so that the manifest can be compared with the review. List the candidate paths. Give the count of reviewed paths outside the candidate and the changed paths the review does not name, as the script printed them, and say that none is a file of this task. State the end-state comparison: the same candidate tree after the run. Do not disclose sensitive paths or content.
2. **Acceptance matrix.** Map every criterion to the expected result, observed result, evidence reference, source and disposition. The source is RUN, for evidence produced by this run, or REUSED, for an earlier record that still applies, named with its date and the identity it was made against. Use PASS, FAIL, UNVERIFIED, OWNER CHECK or CLOSURE ONLY. Count each original criterion once. Keep failure scenarios and definition-of-done items traceable. A required pre-acceptance check without evidence is UNVERIFIED. Keep final owner acceptance separate.
3. **Feasibility, tools and dependencies.** Include exact versions, every required assumption, command or source, observation and limitation. List verified dependencies and note anything outside the approved list.
4. **Command transcripts and tests.** Number commands. Give working directory, redacted invocation, exit status, actual output and any omissions. Include full sanitized output where required. Record test names, pass, fail, ignored and skipped counts, by program. List every name, marked inherited or added against the accepted baseline, so that the next task can take its baseline from this report. Reconcile filtered reruns without double counting. Never substitute sample output.
5. **Demonstrations and regressions.** Include negative and positive controls, failure reasons, restoration, repeated runs, comparisons to accepted behaviour and evidence for corrected findings. For each demonstration that was reused, give the source record's path and date, the files it depends on with the SHA-256 the record gives for each, and the comparison with this candidate's SHA-256 that shows each is unchanged. For each that was run again although a record existed, give the reason. Record every unexpected failure, diagnostic, hypothesis, retry and supporting evidence.
6. **Cleanup and remaining work.** Confirm resources removed and prior state preserved. List deferred findings, assumptions, skipped steps, unresolved risks, owner checkpoints, post-commit checks and relevant local run commands. State actual workflow and publication activity, distinguishing this run from unverified history.

Use FAIL for a confirmed defect or unresolved failure of a required check. Otherwise use INCOMPLETE for missing required proof, implementation drift, unexplained discrepancies, failed cleanup or required manual checks still outstanding. PASS requires every pre-acceptance check to be supported, by this run or by reused evidence that meets the skill's conditions, and an export check tree equal to the candidate tree. Optional deferrals and truly closure-only work must be visible and excluded from passed counts. An intentional negative failure counts as a successful demonstration only when its expected cause is proved.

Redact passwords, connection strings, keys, tokens, authorization headers, private identifiers and customer data as [redacted] before output, including echoed commands and errors. Do not retain raw transcripts containing secrets. Read the saved file back, check the header, matrix totals, evidence links, redactions and final path. If validation fails, withhold PASS and clearly identify the unusable report.
