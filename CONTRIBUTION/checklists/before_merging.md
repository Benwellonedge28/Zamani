# Zamani — Before Merging Checklist

## 1. Document identity

| Property | Value |
|---|---|
| Repository | `Benwellonedge28/Zamani` |
| Path | `CONTRIBUTION/checklists/before_merging.md` |
| Parent | [Checklist governance](README.md) |
| Authority | Root `AGENTS.md` and applicable approved subordinate contracts |
| Inspected revision | `86953f4af2459c3a3ebc598397e77fa47938c9af` |
| Status | Proposed normative specification; approval required |
| Applicability | All current and future components, contributors and repository providers |

## 2. Purpose and ownership

Evaluate the exact integration candidate before merging a pull request. Consume [merge requirements](../git/merge_requirements.md), [code review](../git/code_review.md), [quality gates](../quality/quality_gates.md), [authorization](../governance/authorization.md), [before pull request](before_pull_request.md) and [completion reporting](../agents/completion_reporting.md). These documents retain their authority. This checklist records evidence and eligibility; it does not grant permission, implement a merge service, redefine semantic ownership, establish branch protections or certify production readiness. Normative terminology inherits the constitution. Stronger applicable instructions remain binding.

## 3. Repository reconciliation

AGENTS sections 68–71 require authorized scoped changes, identified baselines, preservation of unrelated work and history, actual approval and verified repository state. Section 69 requires purpose, authorized scope, base revision, affected components, changed files, architectural implications, dependency changes, compatibility implications, security implications, verification performed, verification not performed, known limitations and remaining work. Sections 64–65 require applicable checks without weakening verification. Sections 77–79 distinguish file completion, component completion and production readiness.

At the inspected revision `.github/workflows/ci.yml` declares gate dependencies fmt, clippy, test, wasm and audit, but the gate script explicitly checks only fmt and test. Audit, documentation tests and several other jobs tolerate failures. A green aggregate is therefore insufficient evidence of every applicable obligation. Inspect individual job and step outcomes, applicability and candidate identity. This observation concerns static configuration, not a live run or effective branch protection. Do not alter workflows under this checklist's authority.

## 4. Evaluation record

Create a record per exact candidate using the parent checklist framework. Record assignment, repository, PR identifier, source repository and ref, head commit, target ref and current base commit, merge base, integration tree or queue candidate identity, method, applicable instruction revisions, evaluator, evidence collection time, authorization reference and validity conditions. Record each obligation identifier, applicability, evidence reference, outcome, rationale, blocker, responsible party and required resolution. Do not include credentials or restricted logs in public records. Use the canonical verification outcomes: passed, failed, skipped, cancelled, not executed, inconclusive, not applicable. Not applicable requires a contract-based justification. A mandatory applicable obligation without passing evidence blocks eligibility. Checklist completion does not itself authorize execution.

## 5. Identity, scope and authority

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| BM-01 | Confirm repository and PR identity, open state and intended target. | Fresh provider response with exact identifiers; distinguish fork and same-repository source. |
| BM-02 | Bind source head, target base and merge base to immutable revisions. | Resolved commit identities and comparison provenance; no abbreviated ambiguous SHA. |
| BM-03 | Identify the exact integration candidate and authorized merge method. | Tested tree or provider queue identity and merge/squash/rebase selection. |
| BM-04 | Verify assignment scope and full change inventory. | Reviewed comparison including renames, deletions, modes, generated files and dependency changes. |
| BM-05 | Verify merge-specific authorization and effective actor permission. | Actual approval mechanism, scope, validity and permission evidence; PR approval alone insufficient. |
| BM-06 | Determine effective repository protections. | Applicable branch and organization rules, required reviews/checks, queue and signature policies; unresolved visibility blocks unsupported claims. |

A changed head or target requires reconciliation before execution. A branch name, cached approval or prior conversation is not immutable candidate evidence. Never infer permission from a successful preview or from possession of credentials. Preserve unrelated changes and do not broaden scope to resolve conflicts without authorization.

## 6. Review and architectural integrity

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| BM-07 | Confirm independent review of the exact candidate. | Reviewer identity, review scope, revision and disposition; no fabricated approval or AI impersonation. |
| BM-08 | Resolve blocking findings and required conversations. | Finding-to-correction mapping, regression evidence and required re-review. |
| BM-09 | Preserve canonical ownership, dependency direction and module registration. | Relevant design and integration contracts, affected consumers and reviewed dependency graph. |
| BM-10 | Establish applicable file and component completion. | File-level and integration evidence; explicitly bounded increments must not be described as complete components. |
| BM-11 | Reconcile public interfaces, serialization and compatibility. | Versioned contracts, migration and extension preservation tests; approved breaking changes where applicable. |
| BM-12 | Verify documentation and generated artifacts match the candidate. | Authoritative generation source, reproducibility evidence and reviewed documentation changes. |

Review the complete effective change, not only the last commit. Include unchanged consumers affected by modified interfaces. A planned module is not an implemented dependency. If the candidate intentionally represents a bounded incomplete increment, evaluate the authorized transition and its integration safety without misrepresenting readiness or bypassing mandatory gates.

## 7. Safety, security and resources

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| BM-13 | Enforce Safe Rust and applicable crate-level restrictions. | Source and lint evidence; any permissible external unsafe boundary must have explicit owner approval and separate audit, never override a crate prohibition. |
| BM-14 | Verify security, privacy and sovereignty. | Threat assessment, trust boundaries, capability checks, secret handling and applicable security results; no hidden telemetry or remote control. |
| BM-15 | Verify dependency and supply-chain integrity. | Manifest and lockfile diff, provenance, licensing, advisory and transitive dependency review. |
| BM-16 | Verify resource safety and scalability. | Checked arithmetic, allocation and exhaustion behavior, cancellation, resource accounting and policy-derived limits. |
| BM-17 | Verify semantic preservation across applicable domains and targets. | Independent mathematical or operational reference cases and capability negotiation evidence. |
| BM-18 | Verify recovery and failure behavior. | Applicable negative, interruption, rollback or reconciliation tests with explicit partial-effect semantics. |

POCO-REAF requires preservation of specified meaning on compatible targets, not infinite physical capacity. Do not introduce universal ceilings on qubits, processors, memory, tensor rank, devices or distributed participants. Operational budgets must be explicit, justified and configurable where appropriate. Unsupported capabilities must produce defined outcomes, not silent approximations. Preserve offline-first operation where feasible; disclose inherent network dependencies and obtain required consent for external processing.

## 8. Verification and CI

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| BM-19 | Derive the required verification matrix from applicable contracts and actual workflows. | Commands, target/feature matrix, environment and gate mapping. |
| BM-20 | Verify exact-candidate results for all required checks. | Run identifiers, tested SHA/tree, raw outcomes and logs; no stale or unrelated success. |
| BM-21 | Inspect individual job and step conclusions, including tolerated failures. | Evidence of actual command execution and exit status, not merely aggregate status. |
| BM-22 | Verify regression, integration and applicable performance evidence. | Meaningful assertions, independent oracle where required, benchmark conditions and comparison criteria. |
| BM-23 | Resolve missing, skipped, cancelled, failed or inconclusive mandatory evidence. | Corrective verification or contract-authorized equivalent method satisfying the same obligation. |
| BM-24 | Verify all applicable quality gates and record remaining limitations. | Gate decisions bound to candidate and governing requirements; no readiness inflation. |

Applicable baseline commands include `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`, `cargo build --release`, documentation checks and feature-specific checks. Actual repository configuration and component contracts determine applicability. Do not invent workspace membership or run untrusted candidate scripts with privileged credentials. A rerun that passes does not erase earlier failures; explain flakiness or causal correction. No weakening assertions, disabling checks, suppressing legitimate errors or changing required rules to obtain a green status.

## 9. Execution safeguards

| ID | Mandatory obligation | Required evidence |
|---|---|---|
| BM-25 | Revalidate current head, base, reviews, checks, protections and authorization immediately before merge. | Fresh provider state and comparison against recorded candidate. |
| BM-26 | Use an authorized conditional merge or protected queue that binds execution to the evaluated candidate. | Provider capability and expected revision or queue evidence; client preflight alone is not atomic. |
| BM-27 | Preserve approved method and history; reconcile conflicts and ambiguous responses. | Method confirmation, conflict status and provider operation identity where available. |
| BM-28 | Plan post-merge verification and accountable handoff before execution. | Expected resulting history/tree, verification plan, recovery owner and reporting destination. |

If the available provider cannot enforce the necessary candidate binding, stop and obtain a supported authorized mechanism. Do not silently switch merge method, force-push, bypass protections or directly push to the target. A merge queue may generate a new integration candidate; required checks and approvals must cover that candidate under applicable policy. No automatic deletion of source branches, release publication or deployment follows from merge authorization.

## 10. Post-merge reconciliation

After an authorized merge, retrieve the actual PR state, resulting commit and target ref. Verify method-specific ancestry and resulting tree against the approved integration candidate. Squash and rebase may change commit identities; verify provenance and semantic content rather than assuming identical SHAs. Distinguish a later target advancement from the merge result. Record post-merge checks separately from pre-merge checks. If the response is lost, inspect remote state before retrying; do not duplicate operations. If unexpected effects are observed, preserve evidence, stop further mutations, notify the responsible authority and obtain separate authorization for corrective action. A revert is a new change, not automatic permission to rewrite history.

## 11. Blocking conditions and revalidation

Block merge for unresolved scope, missing authorization, stale candidate evidence, unknown effective protections, unresolved required reviews, conflicts, missing mandatory checks, security defects, unauthorized compatibility breaks, resource safety failures or unverified integration. An approved alternative verification method must satisfy the same substantive obligation; no checklist exception may weaken the constitution or provider protections. Reevaluate affected evidence after changes to source, target, dependencies, toolchain, configuration, workflows, policies, review status or authorization. Retain unaffected evidence only when its continued applicability is demonstrated. Do not impose arbitrary fixed retry counts, evidence capacity or validity periods; derive operational bounds from applicable policy and resources.

## 12. Domain-specific application

Classical and embedded candidates require applicable arithmetic, memory, timing and target behavior evidence. Quantum candidates require canonical quantum semantics, independent mathematical references, measurement and uncertainty handling, and explicit distinction between simulator and physical hardware evidence. HDL candidates require applicable elaboration, synthesis, timing and physical safety evidence; simulation alone does not establish physical suitability. AI and accelerator candidates require tensor shape, numeric tolerance, reproducibility and capability evidence. Distributed candidates require failure, partition, retry, consistency and partial-effect reconciliation evidence. Hybrid candidates must verify cross-domain boundaries and preservation of meaning. Future domains inherit the same evidence and authority rules without introducing a closed domain registry. Document unsupported targets rather than claiming universal execution.

## 13. Acceptance criteria

Each BM-01 through BM-28 obligation has a corresponding measurable acceptance criterion below. Evaluate independently and retain evidence; passing one cannot substitute for another.

- AC-01 (BM-01): Provider confirms exact open PR and target.
- AC-02 (BM-02): All three revision identities resolve and comparison matches.
- AC-03 (BM-03): Candidate tree or queue identity and method are recorded.
- AC-04 (BM-04): Every changed path is accounted for within authorized scope.
- AC-05 (BM-05): Actual merge permission is valid for the operation.
- AC-06 (BM-06): Effective protections are known and satisfied.
- AC-07 (BM-07): Required independent reviews cover current candidate.
- AC-08 (BM-08): Every blocking finding has verified resolution.
- AC-09 (BM-09): Ownership, module and dependency contracts are satisfied.
- AC-10 (BM-10): Applicable completion evidence supports only the claimed scope.
- AC-11 (BM-11): Compatibility and approved migrations pass applicable checks.
- AC-12 (BM-12): Documentation and generated outputs match authoritative sources.
- AC-13 (BM-13): Applicable safety restrictions are satisfied.
- AC-14 (BM-14): Required security and privacy controls have passing evidence.
- AC-15 (BM-15): Dependency changes are justified and verified.
- AC-16 (BM-16): Resource behavior is bounded by actual policy and capability.
- AC-17 (BM-17): Applicable semantic reference cases pass.
- AC-18 (BM-18): Required failure and recovery cases pass.
- AC-19 (BM-19): Required matrix is traceable to current contracts.
- AC-20 (BM-20): Each required check identifies the tested candidate and outcome.
- AC-21 (BM-21): Tolerated failures are individually evaluated.
- AC-22 (BM-22): Regression, integration and required performance criteria pass.
- AC-23 (BM-23): No mandatory applicable evidence remains unresolved.
- AC-24 (BM-24): All required quality gates admit the named transition.
- AC-25 (BM-25): Fresh state matches the approved candidate immediately before execution.
- AC-26 (BM-26): Execution mechanism enforces candidate binding.
- AC-27 (BM-27): Approved method is preserved and ambiguity is reconciled.
- AC-28 (BM-28): Post-merge verification and recovery responsibilities are recorded.

## 14. Verification scenarios

These are required procedural verification cases for any future enforcement implementation, not executed tests.

| ID | Scenario | Expected result |
|---|---|---|
| VS-01 | Head changes after review | Invalidate affected review and checks; require revalidation. |
| VS-02 | Base advances after CI | Recompute integration candidate and verify affected obligations. |
| VS-03 | Aggregate gate green but Clippy fails | Block if Clippy is applicable and required. |
| VS-04 | Audit failure tolerated by workflow | Inspect raw outcome and resolve required security evidence. |
| VS-05 | Review belongs to older SHA | Reject stale review evidence. |
| VS-06 | Required review dismissed | Reevaluate current approval state. |
| VS-07 | PR approval but no merge permission | Do not execute. |
| VS-08 | Unknown organization rules | Do not claim protection compliance. |
| VS-09 | Queue generates new tree | Bind verification to queue candidate. |
| VS-10 | Provider lacks conditional binding | Stop and use supported authorized mechanism. |
| VS-11 | Conflict resolution changes semantics | Require authorized correction and new review. |
| VS-12 | Unrelated file appears in diff | Block until scope reconciled. |
| VS-13 | Unauthorized unsafe code | Block; do not weaken crate restrictions. |
| VS-14 | Hidden telemetry added | Block and escalate security finding. |
| VS-15 | Arbitrary qubit ceiling added | Require policy-derived resource behavior. |
| VS-16 | Serialization breaks older artifact | Require approved compatibility resolution. |
| VS-17 | Simulator passes but hardware untested | Do not claim physical verification. |
| VS-18 | Required test cancelled | Record cancelled and block pending evidence. |
| VS-19 | Benchmark regresses beyond approved threshold | Resolve required performance criterion. |
| VS-20 | Merge response lost | Read remote state before any retry. |
| VS-21 | Squash produces different SHA | Verify resulting tree and provenance. |
| VS-22 | Post-merge check fails | Report failure, preserve evidence and seek authorized correction. |

## 15. Reporting, limitations and handoff

Report the constitutional fields: Assignment; Repository; Base commit; Components inspected; Files inspected; Applicable instructions; Files created; Files modified; Files deleted; Design contracts satisfied; Verification performed; Verification results; Unexecuted checks; Known limitations; Outstanding work; Commit; Pull request; Repository verification status. Include exact candidate identities, merge eligibility, authorization status, actual execution status, resulting commit/tree where applicable and unresolved post-merge verification. Distinguish prepared, authorized, executed and verified operations. Do not claim merged state from a preview or approval.

This proposed document was prepared against the retrieved AGENTS.md and static CI configuration at the identified revision and relevant opening portions of five archived specifications. Exhaustive repository inspection, live protection inspection, independent review, executable checklist enforcement, compilation, CI execution, security scanning, hardware testing and live merge execution were not performed. The BM/AC/VS identifiers and record layout are proposed editorial decisions, not a canonical runtime schema. No remote mutation is authorized by this document. Handoff to [before release](before_release.md) only for a separately authorized release candidate; merge completion does not establish release or production readiness.
