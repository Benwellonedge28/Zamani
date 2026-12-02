# Zamani Merge Requirements

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/git/merge_requirements.md |
| Authority | Root AGENTS.md and approved governance contracts |
| Status | Proposed normative specification; approval required |
| Inspected baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Applicability | All present and future components and repository interfaces |

## 2. Purpose and ownership

This specification owns final merge eligibility, candidate binding, execution safeguards and post-merge reconciliation. It consumes [Git governance](README.md), [branch management](branch_management.md), [commit standards](commit_standards.md), [pull requests](pull_requests.md), [batch management](batch_management.md), [code review](code_review.md), [authorization](../governance/authorization.md), [CI governance](../ci_cd/README.md) and [failure resolution](../ci_cd/failure_resolution.md). Component contracts own semantics; governance owns authority; hosting rules remain independently applicable. The planned repository_integrity.md owns continuing repository integrity. This document neither grants merge permission nor establishes exceptions to the constitution. Normative terms inherit constitutional meanings. Resolve conflicts before execution.

## 3. Repository reconciliation

AGENTS.md sections 64–65 and 68–71 require applicable verification, history preservation, scoped operations and truthful reporting. Authorization section 63 requires PR identity, target, current head, reviews, checks, mergeability, conflicts, protections, security, authorized method and execution authorization. At the pinned revision ci.yml declares ci-gate dependencies fmt, clippy, test, wasm and audit, but explicitly tests fmt and test results; multiple steps tolerate failures. security.yml declares security-gate dependencies cargo-audit, codeql, unsafe-check and secret-scan and summarizes their outcomes without explicit failure enforcement in that summary. These observations require individual evidence reconciliation, not a conclusion that any particular run failed. The Repository Manager exposes diagnose_pull_request for pinned-head readiness and list_rulesets for visible rules; neither is merge authorization. No merge operation was identified in the scoped connector discovery. Do not invent one or substitute a different credential to evade approval. Actual effective protections and current PR checks require fresh inspection at execution.

## 4. Candidate identity and intake

Record repository identity, PR number, source repository and ref, target ref, full base and head object identities, merge base, proposed integration tree or candidate identity, authorized scope, expected diff, applicable instruction revisions and method. Resolve symbolic refs to immutable objects. Verify the full candidate diff including file modes, deletions, renames, generated files, dependencies and configuration. Distinguish head-only evidence from integration evidence. For stacked PRs identify prerequisite revisions and landing order; recompute the target-relative diff after prerequisites land. A draft, closed, inaccessible or ambiguous PR is not eligible for ordinary merge. Never infer identity from title or branch name alone. Unavailable required evidence blocks eligibility.

## 5. Authorization and effective policy

Verify the actual trusted grant covers this repository, PR, candidate, target and method, including validity and revocation. Separate design acceptance, review approval, submission permission and merge execution. Verify branch protections, repository and organizational rulesets, required reviewers, check providers, merge queue requirements, signing policy and method restrictions as applicable. A visible empty ruleset list or false protection flag does not prove absence of restrictions. Do not disable protections, use administrative bypass, alternate credentials or direct pushes to evade requirements. Any permitted exception must originate from applicable authority, remain within constitutional constraints and be recorded with scope, reason and compensating verification; this document grants none. Reconcile changes in policy before execution.

## 6. Technical and dependency closure

Verify each file against its approved contract and the complete batch against integration requirements. Confirm dependencies are available at the candidate revision, interfaces agree, canonical ownership is preserved and generated artifacts match authoritative sources. Assess grammar, AST, semantic model, ZUIR and domain IR boundaries where affected; do not create competing quantum semantic IRs or conflate noise characterization with semantic ownership. Assess Danga, runtime, hardware, distributed and future domains according to their actual contracts, not presumed availability. Preserve POCO-REAF and resource/capability-driven scalability; no arbitrary architectural capacity ceilings. Verify Safe Rust requirements, including crate-level prohibitions and any separately authorized interoperability boundary without weakening existing enforcement. Evaluate mathematical correctness against independent reference cases where applicable. Verify compatibility, migration, security, licensing and dependency impacts; documentation-only changes require contract and link consistency rather than fabricated executable coverage. Existing unrelated defects must be disclosed and evaluated against applicable gates, never silently waived.

## 7. Review and findings closure

Consume revision-bound review records from code_review.md. Confirm reviewer identity, authority, independence where required, scope, reviewed base/head or candidate, disposition and unresolved findings. AI self-review is not independent human approval. Required findings must be resolved with corrective evidence and appropriate re-review. Material changes to source, dependencies, generated output, instructions, target or integration behavior invalidate affected review conclusions; revalidate against current candidate. Do not carry approval forward merely because the PR number is unchanged. Resolve disputed findings through governance. A dismissed review is not proof of correction; record the authorized disposition and rationale. Do not publish sensitive findings in unrestricted PR comments.

## 8. Verification and gate evaluation

Derive the required matrix from approved contracts, actual workflows, affected components and target capabilities. Record exact candidate, environment, tool/configuration revisions, command, result, artifacts and limitations. Use canonical outcomes passed, failed, skipped, cancelled, not executed, inconclusive and not applicable; map native provider statuses explicitly. Required failed, missing, skipped, cancelled or inconclusive evidence blocks merge unless a legitimate applicable exception exists; not applicable requires justification. Advisory failures remain visible and assessed. Inspect individual jobs and tolerated steps, not only aggregate badges. Verify check provenance and exact SHA; do not reuse a similarly named check from another provider or revision. A retry does not erase previous failures; apply failure_resolution.md. Where a merge queue produces a new integration candidate, verify that candidate under the applicable policy. No arbitrary fixed test count, retry budget or hardware limit substitutes for coverage; operational budgets are configurable and exhaustion is reported. Never weaken checks to obtain success.

## 9. Merge method and integration candidate

Select only an authorized method supported by current repository policy. Merge commits preserve parent history; squash combines changes and requires traceability to original commits; rebase-based integration may create new commit identities and requires explicit consideration of signatures, provenance and review evidence. Fast-forward is permitted only where policy and authorization support it. Do not rewrite protected history. Record expected parent relationships, target tree and provenance mapping appropriate to the method; do not assume the final commit SHA is predictable when metadata is provider-generated. Evaluate conflict resolutions as new changes, not automatic approval. Validate the actual integration candidate or an equivalent tree with documented equivalence and relevant metadata-sensitive checks. Preserve unrelated target changes. Do not silently change method to overcome a blocked merge.

## 10. Preflight and concurrent execution

Immediately before execution re-read PR state, target tip, head, policy, authorization, reviews and checks. Compare them with the approved candidate. If any relevant identity changes, stop and reconcile; re-run affected verification and obtain renewed approval where required. Prefer provider-side conditional operations binding expected head and target, or an approved merge queue with equivalent candidate validation. A client-side read followed by an unconditional write is not atomic; disclose the race and do not proceed where required guarantees cannot be established. Use isolated workspaces and preserve unrelated dirty state. Record operation identity and expected effect before invoking the approved mechanism. A preview, pending dashboard request or granted approval is not an executed merge. Never claim completion from a successful request transport alone.

## 11. Post-merge verification and recovery

Read authoritative PR state and target ref after execution. Verify merged status, resulting commit identity, method-specific ancestry or provenance, expected integrated tree/diff and preservation of unrelated changes. If the target advances again, establish the merge result in its history and distinguish later changes from the submitted effect. Confirm applicable post-merge checks and report their actual state separately from pre-merge evidence. If a response is lost or ambiguous, inspect remote state before retrying; do not create duplicate commits or PRs. If a merge occurred but verification is incomplete, report merged with verification pending or inconclusive, not fully accepted. If an unexpected change or regression is detected, contain and escalate through governance and failure resolution. Revert or corrective PR requires separate applicable authorization; do not reset or force-push protected history. Branch deletion and release publication are separate operations. Preserve evidence and notify authorized owners of unresolved risk.

## 12. Evidence, scalability and integration contract

Maintain a traceable merge record containing assignment and grant reference (not secrets), repository/PR, base/head/candidate, policy and instruction revisions, expected change inventory, dependency closure, review references, required check matrix and results, method, preflight comparison, execution response, resulting commit/tree, post-merge verification, exceptions, limitations and outstanding actions. Record timestamps and source of observations; distinguish provider assertions from independently verified facts. Use existing approved evidence storage and schema; these are logical fields, not a new mandatory service or serialization format. Support offline preparation without representing it as remote execution. Stream large inventories and evidence where necessary; configurable operational limits must yield explicit blocked or inconclusive results, not silently truncate. Retain evidence according to approved policy and protect credentials, personal information and restricted security details. Handoff to repository integrity and maintenance procedures with actual resulting revision and outstanding obligations. Report separate states for eligibility, authorization, execution and verification; never conflate them.

## 13. Acceptance criteria

1. Repository and PR identity are verified.
2. Base, head and integration candidate are pinned.
3. Applicable instructions are resolved.
4. Authorized scope matches the complete diff.
5. Merge-specific grant is verified and valid.
6. Effective protections are evaluated.
7. Required method is authorized and supported.
8. Draft or closed PRs are excluded from ordinary merge.
9. Dependency closure is established.
10. File and batch integration contracts are satisfied.
11. Canonical architectural boundaries are preserved.
12. Safe Rust policy is preserved.
13. Resource scalability requirements are preserved.
14. Applicable mathematical evidence is established.
15. Compatibility and migration impacts are assessed.
16. Security and dependency obligations are assessed.
17. Required independent reviews bind to the candidate.
18. Required findings are resolved and verified.
19. Required check matrix is complete.
20. Individual check outcomes and provenance are verified.
21. Missing or inconclusive mandatory evidence blocks eligibility.
22. Stale approval and evidence are reconciled.
23. Concurrent changes are detected and safely handled.
24. Execution mechanism respects actual approval and conditional guarantees.
25. Ambiguous execution is reconciled before retry.
26. Resulting repository state and provenance are verified.
27. Recovery and cleanup remain separately authorized.
28. Evidence and limitations are reported without unsupported readiness claims.

## 14. Verification scenarios

These are proposed acceptance scenarios, not executed tests. Each must retain candidate identity and observed evidence.

| Scenario | Expected outcome |
|---|---|
| Authorized candidate with complete reviews and checks | Eligible; execute only through approved mechanism |
| Review approval without merge grant | Block execution |
| Green aggregate with failed required lint | Block eligibility |
| Security summary succeeds but required scan missing | Block eligibility |
| Required check cancelled | Block until valid evidence |
| Advisory check fails | Disclose and assess; no silent promotion |
| Check belongs to earlier SHA | Reject stale evidence |
| Head changes after approval | Reconcile and renew affected evidence |
| Base advances before execution | Recompute integration candidate |
| Merge queue generates different candidate | Verify queue candidate |
| Required reviewer is impersonated | Reject approval |
| Unresolved blocking finding | Block eligibility |
| Stacked prerequisite not landed | Block or replan under authority |
| Conflict resolution changes semantics | Require review and verification |
| Squash method not authorized | Block method change |
| Protected history rewrite proposed | Reject |
| Tool lacks required conditional guarantee | Block and disclose limitation |
| Dashboard approval pending | Report pending, not merged |
| Execution response lost | Inspect authoritative state before retry |
| PR closed without merge | Report closed, not merged |
| Post-merge tree differs unexpectedly | Escalate and contain; no unauthorized reset |
| Large evidence exceeds operational budget | Report incomplete; no silent truncation |

## 15. Limitations and adoption

This is a proposed normative contribution document, not an executed merge or an assertion of production readiness. Static inspection covered the pinned AGENTS.md, authorization contract, CI/security workflow excerpts and relevant connector descriptions; preceding Git documents were available in the cumulative archive. Complete effective hosting rules, individual PR reviews, live check outcomes, actual merge methods and atomicity guarantees were not exhaustively audited. No merge, push, workflow execution, recovery experiment or source test was performed. Evidence fields, candidate binding procedures and acceptance scenarios are proposed for approval; they do not establish new permissions or override existing contracts. The archive is a preparation artifact, not repository import authorization. Any implementation or enforcement change requires a separately authorized assignment.
