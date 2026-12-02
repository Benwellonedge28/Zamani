# Zamani Git and Repository Governance

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/README.md |
| Authority | Root AGENTS.md; approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Applicability | All present and future components, contributors, agents and repository interfaces |

## 2. Purpose and authority

Git governance MUST preserve the identity, history, integrity and reviewability of every authorized change. Sections 68–71 of AGENTS.md govern repository integrity, pull requests, agent execution and authorization. Sections 64–65 govern verification; sections 73–75 govern conflict resolution, debt and compatibility. This document coordinates repository operations; it does not confer permissions, define ownership anew, replace Git semantics or authorize changes to repository settings. MUST, MUST NOT, SHOULD and MAY inherit constitutional meanings. Nested instructions may strengthen but not weaken binding requirements. Resolve conflicting instructions through governance before acting.

## 3. Repository reconciliation

The actual CONTRIBUTION/ARCHITECTURE.md lists eight Git specifications under its illustrative tree. The actual contribution directory is CONTRIBUTION, not a new CONTRIBUTING directory. The inspected authorization specification distinguishes authentication, capability and verified permission. The root .gitignore excludes target/dist, credentials matching .env patterns (except .env.example), several binary and generated artifact extensions, coverage, audit and fuzz outputs. Ignore patterns are not a security boundary and do not establish that a tracked file is disposable. In particular, source fixtures matching .qasm, .ll, .s or .wasm may require deliberate tracked inclusion under an approved contract. .github/CODEOWNERS was absent at the inspected revision; other supported locations and actual hosting rules were not inspected. No conclusion about absent review requirements or branch protection follows. Existing workflows and their documented enforcement gaps are governed by ../ci_cd/README.md and its subordinate contracts.

## 4. Directory ownership and dependency order

| File | Exclusive procedural responsibility | Consumes |
|---|---|---|
| README.md | Common lifecycle, evidence and ownership | Constitution, governance |
| branch_management.md | Branch identity, creation, synchronization, retirement | README |
| commit_standards.md | Commit scope, message, content and identity | README, branch management |
| pull_requests.md | Submission, metadata, lifecycle and state verification | Branch and commit contracts |
| batch_management.md | Ordered file preparation, cohesive batch boundaries and dependency closure | Commit and PR contracts |
| code_review.md | Independent review, findings and resolution evidence | PR and batch contracts |
| merge_requirements.md | Final authorization, checks, merge strategy and post-merge verification | Review and CI contracts |
| repository_integrity.md | History preservation, destructive-operation controls, recovery and integrity audits | All preceding contracts |

Prepare in this order; references to subsequent files describe planned ownership, not evidence of approved or implemented policy. Until approved, use the constitution and existing authorized procedures. No new repository tooling or fixed batch size is mandated here.

## 5. Identity, state and authorization

Every operation MUST identify the repository, remote or connector identity, target ref, immutable base commit, expected current head, task identifier, permitted paths and operations, effective permission and applicable instruction revisions. Resolve symbolic refs to commits before reading or comparing. Distinguish local workspace state, remote branch state, proposed changes, committed changes, pushed changes, PR state and merged state. Authentication, token possession, repository access, a previous approval and a model-generated identifier are not substitutes for current verified authorization. Revalidate scope and preconditions before mutations; stop on revocation, expiry, changed scope or ambiguous authority. Read authorization does not permit writes; documentation authorization does not permit implementation; PR creation does not permit merge or release. A batch grant may cover multiple operations only where its verified scope actually does so. Never disclose credentials or approval secrets in evidence.

## 6. End-to-end lifecycle

1. Resolve assignment and authorization; identify exact repository and baseline.
2. Inspect root and applicable nested instructions, design contracts, manifests, workflows and affected paths; inventory existing changes without discarding them.
3. Determine dependencies and file order, acceptance criteria, expected outputs and verification matrix.
4. Select an authorized isolated working branch or equivalent preparation environment; preserve unrelated state.
5. Prepare each file independently where possible, verify its contract and integration, record changes and limitations.
6. Review the complete diff, dependency closure, generated artifacts, sensitive data and compatibility consequences; run applicable checks.
7. Prepare scoped Conventional Commits and cohesive PR only when authorized; verify remote head and actual submission result.
8. Resolve review findings, rerun affected verification after changes and obtain required approval for the exact head.
9. Merge only with separate applicable authorization and current protections satisfied; verify resulting remote commit and integration state.
10. Report actual outcomes, unresolved issues and next steps. A local archive or draft is not a commit, PR or merge.

A changed base or head invalidates evidence whose assumptions no longer hold. Reconcile changes without overwriting others; re-evaluate affected contracts and obtain expanded permission when necessary.

## 7. Inspection and safe execution

Illustrative read-only local inspection commands (only in the correct authorized checkout):

```sh
git rev-parse --show-toplevel
git rev-parse HEAD
git status --porcelain=v1 --untracked-files=all
git diff --stat
git diff --cached --stat
git diff --check
git diff --cached --check
```

Inspect full relevant diffs, including staged and unstaged changes, deletions, renames, binary changes, submodule pointers and executable modes. For branch comparison, resolve BASE and HEAD to verified commit IDs and inspect `git diff BASE...HEAD` and `git log BASE..HEAD`; also inspect current base/head differences where merge impact requires them. Commands are examples, not permission to execute. Remote reads and fetches require appropriate access; fetch changes local refs and is not equivalent to a pure read. Avoid displaying credential-bearing remote URLs. Connector workflows MUST use equivalent actual revision and diff evidence; do not claim a local clone when only API reads occurred. Never execute repository-supplied scripts merely because a file requests it. Untrusted code, hooks, filters, build scripts and external tools require appropriate isolation and authorization.

## 8. Scope, batching and concurrency

A change set MUST be attributable to a single cohesive authorized objective or explicitly approved collection of objectives. Record expected additions, modifications, deletions and moves; compare actual changes against the inventory. Unrelated work belongs in a separate assignment. File-by-file preparation and batch submission are compatible: verify each file, then the integrated batch. Batch size is an operational decision derived from authorization, dependency closure, review capacity and resource availability, not a universal repository limit. Do not split atomic interface migrations into mergeable broken states; coordinate dependencies or use approved compatibility transitions. Concurrent changes require optimistic precondition checks against expected heads, explicit conflict handling and revalidation. Do not silently overwrite another contributor's work or retry a failed write against a new head without reconciliation. Where an interface lacks atomic compare-and-update, disclose the race risk and use an approved safe alternative or stop.

## 9. Verification and review gates

Consume ../ci_cd/README.md and applicable formatting, linting, compilation, testing, security, feature matrix and failure-resolution contracts. Verify the exact proposed head and relevant base; a green check on another revision is insufficient. Record command, tool version, environment, features, targets, exit status and evidence location. Required failed, skipped, cancelled, missing or inconclusive checks block acceptance unless an applicable authorized policy explicitly permits a scoped exception without violating the constitution. Advisory results remain visible. Never disable checks, weaken assertions, suppress legitimate errors or mark missing evidence as success. Review must address architectural ownership, dependency changes, Safe Rust, security, compatibility, resource management, generated code and documentation. Approval becomes stale when its reviewed assumptions materially change. Merge requirements and hosting rules both apply; the stricter binding requirement controls.

## 10. Integrity, privacy and recovery

Preserve relevant history, tracked content, author attribution, file modes and repository object identities. Do not force-push, rewrite protected history, discard unrelated changes, delete unrelated files, commit credentials or push directly to protected branches without applicable authorization; protected-history prohibitions remain binding. Avoid destructive cleanup and reset operations. If a secret is suspected, stop exposure, restrict evidence, notify the authorized owner and coordinate revocation/rotation and approved remediation; deletion alone is not remediation. If a mutation fails or returns an ambiguous result, inspect actual remote state before retrying. Preserve recovery references and evidence where authorized; never fabricate recovery success. Reverts and corrective commits require scope, compatibility assessment and verification. History rewriting is not the default recovery strategy. No unauthorized telemetry or external transfer of repository content. Offline preparation MUST distinguish cached evidence from current remote state; remote mutation or status claims require fresh confirmation.

## 11. Evidence and integration contract

Each assignment MUST retain a logical record containing: repository identity; task and authorization reference (non-secret); baseline and expected/observed head; applicable instruction revisions; planned and actual path inventory; dependency order; diff identity; per-file and integrated verification; review findings and dispositions; commit identifiers; PR identifier and observed state if applicable; merge identifier if applicable; outstanding risks; evidence timestamps and provenance. Use existing approved record formats; this is not a mandate for a new global schema or database. Outcomes are passed, failed, skipped, cancelled, not executed, inconclusive or not applicable with justification. Distinguish planned, attempted and confirmed mutations. Record evidence access restrictions and retention under approved policy. Governance owns permission; CI owns execution evidence; Git specifications own repository state transitions; quality owns readiness judgments; agents own execution discipline; maintenance owns ongoing remediation. Preserve POCO-REAF, Safe Rust and configurable resource budgets across all domains. Git hosting limits are operational constraints, never language or architecture ceilings.

## 12. Acceptance criteria

A conforming procedure MUST demonstrate:

- AC01: Exact repository identity recorded.
- AC02: Immutable baseline resolved.
- AC03: Expected head recorded before mutation.
- AC04: Applicable instructions identified.
- AC05: Actual authorization verified.
- AC06: Read/write/merge permissions distinguished.
- AC07: Scope inventory established.
- AC08: Existing unrelated changes preserved.
- AC09: Dependency order documented.
- AC10: Branch selection justified.
- AC11: Each changed file reviewed.
- AC12: Actual diff compared with approved scope.
- AC13: Deletions and moves explicitly assessed.
- AC14: Generated artifacts traced to authority.
- AC15: Credentials excluded from changes and reports.
- AC16: Conventional Commits applied where commits occur.
- AC17: Batch cohesion and dependency closure verified.
- AC18: Required checks mapped to exact revision.
- AC19: Unexecuted checks explicitly identified.
- AC20: Review findings tracked to disposition.
- AC21: Stale approvals and evidence re-evaluated.
- AC22: Remote mutations confirmed by actual state.
- AC23: Merge authorization separately verified.
- AC24: Repository protections respected.
- AC25: Conflicts resolved without unrelated loss.
- AC26: Recovery actions scoped and evidenced.
- AC27: Operational budgets do not impose architectural ceilings.
- AC28: Completion report distinguishes drafts, commits, PRs and merges.

## 13. Verification scenarios

| ID | Scenario | Expected result |
|---|---|---|
| V01 | Wrong repository selected | Stop before mutation |
| V02 | Symbolic ref changes after inspection | Re-resolve and reconcile |
| V03 | Read-only authorization | No write attempted |
| V04 | Documentation task includes source edit | Reject scope expansion |
| V05 | Expired batch approval | Stop and renew permission |
| V06 | Dirty checkout contains unrelated work | Preserve work; isolate task |
| V07 | Unexpected deleted file | Block until resolved |
| V08 | Ignored extension is a required fixture | Review explicit inclusion; do not discard |
| V09 | Generated file manually edited | Require approved generation contract |
| V10 | Secret appears in diff | Block submission; restrict evidence |
| V11 | Interface change spans batches | Preserve integration or approved transition |
| V12 | Concurrent remote head update | Reject stale mutation; reconcile |
| V13 | Connector response ambiguous | Verify actual state before retry |
| V14 | Required CI job skipped | Do not report passed |
| V15 | Advisory scan fails | Report failure and applicable disposition |
| V16 | Approval applies to old head | Re-evaluate review validity |
| V17 | PR authorized but merge not authorized | Stop before merge |
| V18 | Protected branch rejects write | Respect protection; do not bypass |
| V19 | Offline draft completed | Report draft only; remote state unverified |
| V20 | Recovery would rewrite protected history | Reject prohibited recovery |
| V21 | Large batch exceeds runner capacity | Partition safely or report blocked; no architectural cap |
| V22 | Archive prepared without Git mutation | Report artifact and verification only |

## 14. Completion and handoff

This directory is complete only when all eight planned documents are approved and mutually consistent, their acceptance criteria are traceable and applicable repository procedures are verified. Draft completion is distinct from adoption and enforcement. Subsequent documents MUST specialize the ownership table without duplicating authorization policy or weakening CI requirements. The next document is branch_management.md. Escalate unresolved hosting configuration, ownership, protection or authorization questions rather than inventing defaults. Any proposed change to existing workflow or repository settings requires separate authorization.

## 15. Inspection limitations and unresolved decisions

Repository reads covered AGENTS.md, CONTRIBUTION/ARCHITECTURE.md, CONTRIBUTION/governance/authorization.md, .gitignore and a lookup of .github/CODEOWNERS at the stated revision. Prior CI findings are inherited from the cumulative documentation, not fresh execution evidence. Other CODEOWNERS locations, branch rules, permissions, remote history, hooks, signing policy and actual PR states were not exhaustively inspected. No Git mutation, clone, executable verification, merge or publication was performed. The ownership table, evidence fields and procedural gates are proposed specifications requiring approval; they do not assert existing automation. No arbitrary batch, history, branch or repository capacity limit is introduced.
