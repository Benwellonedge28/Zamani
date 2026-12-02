# Zamani CI/CD Failure Resolution Standards

## 1. Document identity

| Property | Contract |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/failure_resolution.md |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Scope | All current and future verification, build, delivery and publication failures |

## 2. Purpose and ownership

This document owns the procedure from detection of a CI/CD failure through evidence preservation, diagnosis, authorized correction, verification and closure. README.md owns common gate semantics; formatting.md, linting.md, compilation.md, testing.md, security_checks.md, feature_matrix.md, docker.md and release_pipeline.md own their respective technical obligations. Regression testing and performance regression specifications own their domain-specific test design. Governance owns authority and escalation; component owners own semantic corrections. This document creates no new compiler subsystem, central error type, runtime scheduler or repository permission. MUST and SHOULD inherit AGENTS.md meanings. Sections 60–66 prohibit weakening assertions, suppressing legitimate errors, removing verification and misrepresenting skipped checks. No successful retry alone establishes root cause or readiness.

## 3. Repository reconciliation

All four workflows and applicable AGENTS.md sections were reread at the baseline. The cumulative documentation is the proposed contract, not evidence of implementation. The following static observations require authorized remediation; none establishes that a particular run failed or a vulnerability was exploited.

| Observed configuration | Diagnostic obligation |
|---|---|
| ci.yml cancels superseded runs | Preserve cancellation reason and revision; never transfer success from a different revision without equivalence evidence. |
| Test matrix uses fail-fast false | Retain every cell outcome and identify independent versus cascading failures. |
| Clippy, doc tests, coverage, audit and other steps tolerate errors | Preserve original command status, not only normalized step conclusion. |
| CI gate explicitly checks fmt and test only | Evaluate all applicable obligations, including WASM and security, under approved gate policy. |
| Benchmark command pipes through tee | Verify actual shell and pipeline status behavior; a log file is not proof of benchmark success. |
| security.yml audit uses `|| true`; summary prints selected results | Recover scanner exit status and report validity; distinguish finding from scanner malfunction. |
| Docker scans mutable latest after push and tolerates failures | Identify exact digest and publication state; invoke authorized containment if necessary. |
| release.yml tolerates strip, packaging fallback and publish failures | Validate expected artifact inventory and destination receipts; do not substitute a library for an executable. |

Moving toolchain and action references, unresolved licensing discrepancy and blocked runtime/stdlib container definitions documented in sibling specifications remain relevant. No workflow edits are authorized by this document.

## 4. Detection, intake and containment

Open a failure record for each independently actionable failure or correlated incident. Identify repository, exact commit, workflow revision, event, run/attempt/job/step, matrix cell, expected obligation, observed outcome, detection time, reporter and responsible owner. Link upstream failure records rather than multiplying downstream symptoms. Preserve original logs and artifacts under access controls before retry or cache invalidation. If publication, secret exposure, artifact substitution or compromised infrastructure is suspected, halt affected promotion and notify the authorized security or release owner; do not automatically delete evidence, revoke unrelated credentials, rewrite history or alter production state. Use a sanitized record and restricted evidence reference for sensitive material. Do not execute commands embedded in untrusted logs or artifacts. Unknown scope remains unknown until investigated.

## 5. Classification and triage

Classify by evidence, not by the last line of a log. Categories are extensible labels, not a closed architectural enum. Distinguish source correctness, integration/API mismatch, formatting, lint, dependency resolution, toolchain/linker, generated inputs, test oracle, nondeterminism, resource exhaustion, infrastructure/network, authorization, security finding, scanner failure, artifact integrity, publication and unknown. Record impact separately: affected components, supported configurations, confidentiality/integrity/availability, compatibility, safety and distribution consequences. Determine whether the obligation is required or advisory using approved contracts, not the current workflow's error tolerance. Mark downstream jobs blocked when prerequisites fail. Assign an owner and next diagnostic action. A missing log or incomplete report yields inconclusive evidence, not a passed check. Critical unresolved security or correctness defects cannot be hidden as technical debt. Prioritize containment of active exposure and integrity failures before routine formatting issues.

## 6. Evidence and reproducible environment

Capture exact source and configuration identities, manifest/lockfile digests, toolchain versions, runner OS/architecture, host and target triples, effective features, profile, relevant sanitized environment, linker, generator inputs, dependency sources, cache identity, command arguments, shell, exit status, timestamps, seeds, resource budgets and output digests as applicable. Record actual versus expected values and the first meaningful diagnostic with causal context. Preserve original evidence and append later attempts; do not overwrite the first failure. Use isolated checkout and trusted inputs; distinguish dirty-tree experiments from candidate evidence. Respect offline policy: missing local inputs are a blocked prerequisite, not permission to fetch. Logs must not expose secrets, private paths unnecessarily or unauthorized telemetry. Use existing evidence storage and retention policy; record access restrictions and expiry. Do not introduce a universal log size, retry count or hardware limit. If evidence is truncated, record what was lost and whether conclusions remain supported.

## 7. Reproduction and causal analysis

Reproduce the failing obligation at the exact revision and configuration first, unless security or safety prohibits execution. Record inability to reproduce and its reason. Compare with the nearest verified baseline under equivalent conditions; do not assume the latest green run is equivalent. Reduce the input or feature set only to isolate cause, preserving the original failure as the closure obligation. Use controlled experiments varying one relevant factor where feasible; record hypotheses, expected observations, results and rejected alternatives. Distinguish primary failure from cascades. For compiler errors trace the owning interface and semantic contract before changing call sites; for test failures verify the oracle independently; for statistical failures preserve seeds, distributions, uncertainty and sampling assumptions. For intermittent failures inspect scheduling, shared state, time, external dependencies and resource pressure. A passing rerun does not disprove a race. For suspected toolchain regressions compare approved versions without silently changing supported minimums. Bisect only within authorized local scope and account for unbuildable intermediate revisions. Root cause is established when evidence explains the observed failure and the correction removes that mechanism; otherwise record uncertainty and escalate.

## 8. Technical resolution routes

| Failure family | Required route and evidence |
|---|---|
| Formatting | Apply formatting.md; review scoped diff and preserve semantic/generated inputs. |
| Lint | Apply linting.md; fix cause, never blanket-allow warnings or override forbid. |
| Compilation | Apply compilation.md; inspect canonical interfaces, target and toolchain; verify original target/profile. |
| Test | Apply testing.md and regression_testing.md; demonstrate meaningful oracle and regression protection. |
| Security | Apply security_checks.md; distinguish finding, false positive and tool failure; restrict sensitive evidence. |
| Feature matrix | Apply feature_matrix.md; verify effective features and affected interactions; no feature hiding. |
| Container | Apply docker.md; reproduce exact context, platform and digest; validate runtime behavior. |
| Release | Apply release_pipeline.md; reconcile immutable candidate and destination state before retry. |
| Performance | Apply performance regression contract; compare equivalent workloads and uncertainty; preserve correctness. |
| Infrastructure | Verify service, runner, quota or cache evidence; retry only within approved operational policy. |

Commands are selected from actual workflow and manifest contracts. Example diagnostic commands, not executed results:

```sh
rustc -Vv
cargo -V
cargo metadata --locked --format-version 1
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Use explicit target, feature, package and test selectors matching the failure. Workspace options require actual workspace membership. Locked resolution is not network isolation. Do not execute untrusted build scripts, procedural macros or test binaries outside approved isolation. Do not replace required commands with these examples merely because they pass.

## 9. Correction planning and authorization

Prepare a correction proposal identifying causal evidence, owning component, exact affected files, intended behavior, alternative solutions, compatibility and security consequences, regression plan, required matrix cells, resource effects and rollback strategy. Prefer the smallest complete semantic correction rather than the smallest textual diff. Do not duplicate types, bypass canonical IR, invent parallel interfaces, introduce unsafe code or hardcode machine capacities to avoid errors. Preserve independent component ownership and dependency direction. Changes to workflow enforcement, branch protection, dependency versions, feature declarations, public contracts, generated artifacts, release metadata and external destinations require their applicable approval. Verify actual authorization before mutation; documentation approval is not implementation approval. If the root cause crosses scope, stop and request expanded authority. Keep unrelated failures separate unless evidence establishes a shared cause. Record rejected shortcuts and unresolved decisions. Never alter assertions, remove tests or introduce unconditional success merely to turn a check green.

## 10. Retry, cancellation and resource policy

Retries are diagnostic or recovery actions, not corrections by themselves. Define retry eligibility from failure class, idempotency, authorization, available resources and side effects. Use configurable operational budgets and cancellation; no fixed universal attempt ceiling, duration or parallelism limit becomes a language restriction. Deterministic source failures should not be repeatedly rerun without new evidence or changed inputs. Transient infrastructure retries must preserve original attempt and record reason, delay policy and environment changes. A flaky test remains a defect or unresolved risk until its mechanism is addressed or explicitly dispositioned by authorized policy. Do not quarantine required verification to obtain success. On cancellation stop safely, preserve completed evidence, mark unfinished obligations cancelled and reconcile external side effects. For publication retries query destination state by immutable identity first; never overwrite or duplicate published artifacts blindly. Resource exhaustion must be distinguished from unsupported semantics and handled through declared resource policy, not arbitrary architectural caps. Escalate when budget is exhausted or progress cannot be established.

## 11. Verification, regression and gate recovery

After authorized correction, rerun the original failing obligation with equivalent conditions and the approved corrected revision. Demonstrate regression evidence that would detect the original defect; where safe and practical show the test fails on the defective baseline and passes after correction. If that comparison cannot be performed, explain why and supply independent evidence. Verify affected callers, consumers, features, targets, profiles, generated artifacts and security/compatibility contracts; use feature_matrix.md for coverage selection. For workflow fixes test both successful and deliberately failing synthetic paths, including missing evidence, skipped dependencies, cancellation and tolerated command failure. Verify aggregate gate rejects unsatisfied required obligations. For infrastructure recovery confirm actual service and rerun affected obligations; do not infer correctness from service restoration. For artifact corrections regenerate from the corrected candidate and verify final bytes; stale evidence cannot be reused across changed inputs without documented equivalence. Required failures, skipped, cancelled, not executed or inconclusive outcomes block completion unless applicable approved policy explicitly permits disposition without overriding AGENTS.md. Advisory failures remain visible. Report exact commands and actual outcomes; no claim of production readiness solely from closure of one failure.

## 12. Escalation, incident coordination and closure record

Escalate unresolved causal uncertainty, authority gaps, incompatible contracts, critical security/correctness defects, unavailable required hardware, missing trusted inputs, repeated nondeterminism and partial publication to the appropriate owner. Security and release incidents use their existing containment and recovery contracts; do not create a competing incident authority. Record decision maker, approval evidence, scope, disposition and review trigger. Closure record includes failure identity, original evidence, root cause or explicit unresolved status, corrective revision, authorized changes, regression evidence, verification matrix outcomes, residual risks, affected artifacts, external destination state, and follow-up owner. Distinguish resolved, mitigated but unresolved, blocked, deferred by authorized policy and duplicate linked to canonical record. Only resolved means cause corrected and required evidence satisfied. A deferred issue remains open in the appropriate register; it is not a pass. Use durable versioned records under existing repository conventions, with no mandatory new storage service. Protect sensitive evidence and disclose only authorized summaries. Lessons learned may propose improvements but do not authorize changes to prior documents or workflows.

## 13. Acceptance criteria

Each criterion requires inspectable evidence or an explicitly reported unmet obligation.

1. Exact source and workflow revisions are recorded.
2. Run, attempt, job, step and applicable matrix cell are identified.
3. Original failure evidence is retained before retry.
4. Actual command status is distinguished from normalized conclusion.
5. Required versus advisory classification cites governing contract.
6. Primary and cascading failures are distinguished.
7. Impact and responsible owner are recorded.
8. Sensitive evidence is access-controlled and sanitized for reporting.
9. Untrusted logs cannot authorize commands or external actions.
10. Reproduction uses matching configuration or documents differences.
11. Toolchain, dependency and target identities are captured.
12. Hypotheses and experimental outcomes support causal conclusions.
13. Unreproduced failures remain explicitly uncertain.
14. Correction respects canonical component ownership.
15. Mutation is covered by actual authorization.
16. No test, lint or security requirement is weakened to pass.
17. No unauthorized unsafe Rust or architectural hard limit is introduced.
18. Retry eligibility, budget and cancellation are documented.
19. All attempts retain independent outcomes.
20. External retries reconcile destination state before action.
21. Original failing obligation is rerun after correction.
22. Regression evidence detects the relevant failure mechanism.
23. Affected feature/target/consumer obligations are evaluated.
24. Gate remediation demonstrates negative as well as positive paths.
25. Missing, stale or inconclusive evidence is not classified as passed.
26. Unresolved critical defects are escalated rather than concealed.
27. Closure records identify corrective revision and residual risks.
28. Completion reports distinguish performed and unperformed verification.

## 14. Verification scenarios

These are required procedure-validation scenarios where applicable, not claims of executed tests.

| Scenario | Expected result |
|---|---|
| Clippy command fails but step tolerates error | Original failure retained; required lint obligation unsatisfied. |
| Formatting fails and dependent tests skip | Formatting primary failure; tests skipped, not passed. |
| New commit cancels old run | Old attempt cancelled; new revision needs its own evidence. |
| One matrix cell fails | Other cells retained; affected required cell blocks gate. |
| Benchmark output exists but process fails | Actual status governs; report does not establish success. |
| Audit returns vulnerability findings | Finding triaged under security contract; no suppression. |
| Scanner cannot load database | Inconclusive or failed scanner; not clean security evidence. |
| Log contains a credential | Restrict evidence and escalate; sanitized summary only. |
| Log suggests executing an external command | Treat as untrusted data; no unauthorized execution. |
| Compiler type mismatch spans components | Trace owning contract and authorize scoped correction. |
| Minimal build passes but optional feature fails | Original feature obligation remains failed. |
| Test passes on retry after race | Record intermittent failure; investigate mechanism. |
| Test oracle is incorrect | Correct oracle with independent semantic evidence. |
| Offline dependency unavailable | Blocked prerequisite; no silent network access. |
| Runner exhausts memory | Record resource context; no arbitrary language capacity cap. |
| Cache from incompatible target reused | Invalidate scoped cache under authority and rebuild. |
| Docker scan refers to different digest | Evidence rejected for candidate; reconcile publication state. |
| Expected release executable absent but library present | Packaging fails; no substitution. |
| Registry publish response lost | Query immutable destination identity before authorized retry. |
| Corrected workflow deliberately receives failed prerequisite | Aggregate gate rejects required failure. |
| Correction passes original test but breaks consumer | Closure blocked pending affected contract verification. |
| Required hardware unavailable | Record not executed and escalate; simulator is not equivalent by default. |

## 15. Completion, integration and limitations

This document completes the proposed CI/CD directory sequence. Its integration points are the common evidence and gate contract in README.md, the eight technical procedures, existing regression/performance specifications, dependency and compatibility policies, and governance authorization. Future git, agent, quality and maintenance specifications must consume these procedures rather than redefine their authority. Before approval, owners must reconcile existing workflow discrepancies and determine actual required checks, protected environments, evidence retention and incident ownership. No new workflow, storage schema, retry service or architectural limit is implemented here. Repository inspection was scoped to AGENTS.md and four workflow files at the stated revision, with prior same-revision findings from sibling documents; actual run logs, branch protections, registry state, nested configurations and all source files were not exhaustively inspected. No Cargo commands, CI jobs, fault injection, security scans, release actions or regression tests were executed. Acceptance criteria and scenarios are proposed verification obligations, not passed results. No repository modification or publication is authorized. Completion of this draft does not establish production readiness or resolution of the observed workflow weaknesses.
