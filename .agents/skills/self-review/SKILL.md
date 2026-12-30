---
name: self-review
description: Perform a read-only static review of one LogicShades restaurant ordering task by ID before independent Claude review. Inspect implementation, tests, untracked files, scope and acceptance evidence. Use when the owner wants findings and a handoff, without applying changes.
---

# Review the current implementation

Example request `$self-review M1-01`. Use one unambiguous task ID from the request. Ask for the ID if missing. Treat any attached findings and implementation reports as claims to verify.

## Keep the checkout unchanged

Use only file inspection and read-only local Git queries. Do not run project code, builds, tests, generators, formatters, dependency installers, network requests or workflow commands. Never write a file, update the index, change branches, fix defects, change task status, stage, commit, merge, tag, push or deploy. Keep the review in chat. Keep secrets and private data out of output. Skip real credential files, logs, ignored data, personal files and prospect lists. Review placeholder-only examples where relevant.

1. Locate the intended LogicShades checkout and read `AGENTS.md` first. Follow applicable instructions. Find exactly one `tasks/<ID>-*.md` and confirm its status is Approved. Read the task's referenced plan, interfaces, design, decisions, acceptance tests and definition of done. Use the project rules for the expected branch and base. If the checkout, approved task or essential evidence is missing or the branch is wrong, report INCOMPLETE with the specific issue. Never switch branches to investigate.
2. Inspect the local branch, HEAD and all changes. Use the appropriate local base from the task, normally `main`. Never fetch or compare against an out-of-date remote by default. Use only the following kinds of local queries and file reads.

   - `git --no-optional-locks status --short --branch --untracked-files=all` for all paths, including new files.
   - `git rev-parse --short HEAD` and `git --no-pager diff --no-ext-diff --no-textconv --name-status main...HEAD` for the task's committed changes when the base is main.
   - Inspect relevant tracked changes with path-scoped `git --no-pager diff --no-ext-diff --no-textconv` against the local base's merge point, the index via `--cached`, and the worktree. Check deleted and renamed files. Distinguish staged and working copies if they differ.

3. Open each relevant untracked file directly. Include new tests, lockfiles, build configuration and hidden CI workflows. Check for task changes outside allowed paths without attributing unrelated pre-existing work to Codex. State any unreviewed area. An empty tracked diff is insufficient evidence of an empty task. An empty implementation cannot pass.

## Check the task

- Trace every acceptance criterion and named failure case from entry point through data changes, response and tests. Check that each assertion would fail for the right reason if the implementation broke. Look for false positives, stale results, race conditions, time-dependent tests and missing negative cases.
- Check correctness, error paths, privacy, permissions, isolation and cleanup where applicable. Inspect dependencies and scope against the approved list. Respect deferred decisions. Report unnecessary complexity only when you can show a current cost or defect.
- For M1-01 include loopback and local-only settings, `/health` and `/healthz` rejection, the complete deadline, migration gaps and later schemas, warm-pool outage recovery, request IDs, sensitive log data, restricted privileges including TEMP on cloned databases, SQLSTATE 42501 assertions, isolated fixtures, the local gate and checks-only workflow. Use each later task's own requirements.
- On repeated reviews, inspect the latest files again and verify any previously reported fixes. Do not infer test success from static inspection or from a missing report.

## Return a concise report

Start with PASS, PASS WITH MINOR ISSUES, FAIL or INCOMPLETE for the static review, task ID, branch and HEAD. Give mandatory corrections first, ordered by impact. For each, cite a path and line, failing input or scenario, consequence, violated criterion and minimal remedy. Explain any missing evidence. FAIL requires a concrete defect or missing required coverage. INCOMPLETE means insufficient material for a verdict. Reserve minor issues for optional suggestions.

Include a compact criterion-to-code-and-test table and list outstanding runtime checks. Attribute any user-supplied test results to their source. End with readiness for independent review and a copyable Claude command such as `/implementation-review M1-01` using the actual task ID. Do not invoke Claude, decide owner approval, or automatically run a fix.
