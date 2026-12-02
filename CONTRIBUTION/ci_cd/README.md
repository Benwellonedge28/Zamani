# Zamani CI/CD Governance

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/README.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | All current and future components, verification environments and release channels |

## 2. Purpose and authority

Continuous integration MUST provide trustworthy evidence of the correctness, security, compatibility and reproducibility of a particular change. Continuous delivery MUST preserve the identity and integrity of verified artifacts through authorized publication. Neither a green badge nor a successful workflow invocation establishes production readiness by itself. MUST, MUST NOT, SHOULD and MAY inherit AGENTS.md meanings. Sections 60–66 establish testing, performance, diagnostics, CI governance, verification commands and feature management obligations. Sections governing authorization and completion reporting remain binding. This document neither authorizes workflow edits nor overrides existing required checks. Where observed automation falls short of the constitution, record the discrepancy and seek authorized remediation; do not normalize the discrepancy as policy.

## 3. Repository reconciliation

The workflow directory listing and all four workflow files were retrieved at the baseline revision. The root manifest is a package manifest without an explicit workspace table; workspace-specific commands require actual membership evidence. Its default feature set is empty and lsp, buildsystem, full and omniversal are declared; declarations are not evidence of completed functionality.

| Workflow | Observed configuration | Review finding |
|---|---|---|
| ci.yml | Format, Clippy, OS/toolchain matrix, coverage, WASM, audit, minimal versions, optional benchmarks and CI gate | Gate depends on fmt, clippy, test, wasm and audit but explicitly checks only fmt and test; several steps tolerate failure, including Clippy, audit and doc tests. |
| security.yml | Audit, deny, CodeQL, SBOM, unsafe review, secret scan, fuzz target discovery and security summary | Audit commands use `|| true`; several checks tolerate failure. Security gate prints a summary without explicitly rejecting failed dependencies. Unsafe text search warns above a threshold and is not proof of Safe Rust. Fuzz discovery is not fuzz execution. |
| docker.yml | Native preflight, three component images, PR smoke tests and post-push Trivy | LSP smoke command is empty; scan uses mutable latest tag, tolerates failure and follows publication. Images are linux/amd64 only. |
| release.yml | Tag validation, five target builds, GitHub release and crate publication | Packaging fallback may substitute a library or tolerate missing output; publish tolerates failure. Manual dispatch ref/tag identity and publish job dependency outputs require review. No explicit dependency on completed CI/security workflows is shown. |

These are static observations, not claims of observed failed runs, exploitable vulnerabilities or actual branch protection settings. The workflows use moving action/toolchain references in several places; reproducibility and trust require review of resolved identities. The dependency licensing specification records an unresolved manifest/license discrepancy; release clearance must not presume it resolved. Do not change any workflow under this documentation-only assignment.

## 4. Directory ownership

| Document | Procedural responsibility |
|---|---|
| README.md | Shared governance, evidence, gates and integration |
| formatting.md | Formatting scope, tools and checks |
| linting.md | Lint policy, diagnostics and justified exceptions |
| compilation.md | Build targets, profiles, toolchains and compilation evidence |
| testing.md | Test selection, execution and result integrity |
| security_checks.md | Security scanning, findings and enforcement |
| feature_matrix.md | Supported configurations and matrix coverage |
| docker.md | Container build, verification and distribution |
| release_pipeline.md | Release identity, promotion, publication and recovery |
| failure_resolution.md | Root-cause diagnosis and controlled remediation |

Companion documents are planned, not asserted approved. Git governance owns branch protection, review and merge authorization; dependency governance owns admission and graph changes; compatibility owns public contract transitions; component owners define semantic verification; security owners assess findings; release owners authorize distribution. Danga retains its approved task orchestration contracts. CI must consume these authorities rather than invent competing implementations. Use the actual CONTRIBUTION path, not the illustrative CONTRIBUTING spelling in the architecture proposal.

## 5. Verification planning and scope

Before a change, pin the repository revision, inspect applicable AGENTS, manifests, lockfiles, workflow triggers, job dependencies, scripts, toolchain configuration and component acceptance criteria. Identify changed files, affected dependency closure, host and target environments, features, profiles, generated artifacts, public contracts and security boundaries. Establish required versus advisory checks from approved policy and actual repository configuration; conflicts must be escalated. Documentation-only changes require relevant documentation and integrity checks, not invented compilation results. Existing required branch checks remain applicable until authorized policy says otherwise. A missing runner, unsupported target, unavailable secret or exhausted budget is a recorded limitation, not success. Review changed baselines before reusing evidence.

## 6. Execution contract

Use isolated, appropriately trusted runners and explicit inputs. Record exact source revision, tool versions, dependency resolution, environment, target, features, command, exit status, timestamps and relevant output. Separate host tooling from target artifacts. The baseline commands in AGENTS.md include `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all`, and `cargo build --release` where applicable; documentation, feature, security and component-specific checks supplement them. These are not a replacement for actual workflow commands. Use workspace flags only when supported by the actual manifests. Use locked resolution where required; do not silently regenerate lockfiles. Offline verification must distinguish prepared caches from missing inputs and must not silently fetch when offline operation is required. Preserve raw exit status when collecting logs through pipes or wrappers. A retry records the original failure and the reason for retry; it must not erase evidence.

## 7. Gate semantics and evidence

For every applicable check record its stable identity, requirement, configuration, result, evidence location, baseline and reviewer disposition. Proposed procedural outcomes are passed, failed, skipped, cancelled, not executed, inconclusive and not applicable; these are not a new runtime enum. Passed requires actual execution and satisfied assertions. Not applicable requires a documented scope rationale. Advisory failures remain visible and must not be called passes. Required failures, missing results, cancelled runs and inconclusive checks block the affected gate unless an expressly permitted and authorized exception exists. No exception may override binding safety requirements. Aggregators must evaluate every required dependency result and reject absent or unexpected outcomes. A summary-only job is not enforcement. Preserve raw step outcomes even where the CI provider reports a successful conclusion after tolerated errors. Evidence must correspond to the exact candidate revision and configuration; stale success cannot authorize a changed candidate.

## 8. Safety and security

Safe Rust applies across feature combinations, targets, binaries, tests and generated first-party code under applicable contracts. Text search and warning thresholds do not establish absence of unsafe code; use compiler-enforced policy and appropriate source/dependency review. Distinguish first-party prohibition from external dependency exposure assessment. Treat untrusted PR inputs, scripts, macros, build dependencies, caches and artifacts as untrusted. Restrict credentials and write permissions to authorized jobs; untrusted changes must not gain publication privileges. Pin or otherwise verify external action and tool identities according to approved policy. Prevent secret disclosure in logs and artifacts; redact without falsifying outcomes. Record vulnerability database identity and freshness; an unavailable scanner is not a clean scan. Fuzz target existence is not execution. Security findings require owner disposition and evidence before affected clearance.

## 9. Portability, features and resources

Derive matrices from approved support claims, manifests and capability contracts, not a closed list of existing runner types. Distinguish compilation, execution, simulation and physical hardware verification. A WASM build is not evidence of all embedded or accelerator support. Minimal, default, optional and aggregate feature configurations require coverage according to their intended compatibility matrix; unsupported combinations must be explicitly rejected. No feature may bypass semantic or security verification. CI timeouts, parallelism, retention and runner quotas are operational settings, not universal limits on Zamani programs, qubits, devices, memory or distributed participants. Select budgets according to actual workload and policy; report resource-limited verification as incomplete. POCO-REAF requires explicit capability matching and semantic preservation, not a claim that every artifact runs unchanged on every target.

## 10. Reproducibility and artifact promotion

Record source and configuration digests, dependency graph, toolchain and build environment identities, target, feature set and artifact digests. Cache keys must distinguish incompatible build inputs; cache hits do not replace verification. Verify downloaded artifacts against trusted provenance and integrity evidence. Build once and promote the same verified artifact where supported; if rebuilding is required, record new identity and repeat applicable checks. Distinguish reproducible dependency resolution from byte-identical binaries and document nondeterministic inputs. Require expected artifact type, count, identity and nonempty content before promotion; never substitute an unrelated library for an executable. Container scans must identify the exact digest being cleared. Mutable tags alone cannot bind evidence to an image. Publication requires explicit authority, satisfied release gates, verified licensing obligations and recorded destination outcomes. Partial publication requires recovery or withdrawal procedures; do not report complete delivery after a failed destination.

## 11. Failure handling and governance

Preserve failing logs and reproduce with the same inputs where possible. Classify implementation, test, configuration, dependency, infrastructure and policy failures based on evidence, not convenience. Diagnose root cause before proposing changes. Do not remove tests, suppress legitimate errors, weaken assertions, add unconditional success, or disable security or branch protections to obtain green status. Separate genuinely advisory checks from required checks through approved policy, not ad hoc tolerance. Fix only authorized scope; escalate pre-existing defects outside it. Review workflow changes against their own negative tests, including failing required jobs and missing artifacts. Emergency response must preserve security invariants and record authority, scope, duration and restoration criteria. No automated agent may infer merge or release permission from a successful check.

## 12. Integration and reporting

The change owner supplies impact and verification plans; component owners supply semantic acceptance; CI owners maintain execution contracts; security and dependency owners supply risk dispositions; release owners verify promotion evidence; authorized reviewers decide merge or release. Report candidate revision, changed scope, required matrix, commands executed, results, skipped or unexecuted checks, unresolved defects, artifacts and approval references. Distinguish local checks from remote CI and static inspection from executed tests. Retain evidence according to approved policy and privacy requirements. If retention expires, regenerate necessary evidence rather than asserting unavailable results. This record is procedural, not a new centralized schema or mandatory service. Integration with future providers must preserve these semantics without binding Zamani to GitHub Actions.

## 13. Acceptance criteria

- CI-01: Applicable AGENTS and workflow files identified at a pinned revision.
- CI-02: Actual package/workspace configuration established.
- CI-03: Changed scope and affected components recorded.
- CI-04: Required and advisory checks explicitly distinguished.
- CI-05: Each required check has objective acceptance conditions.
- CI-06: Commands and environment identities recorded.
- CI-07: Raw failure status survives log collection.
- CI-08: Required failed jobs prevent gate clearance.
- CI-09: Required skipped or cancelled jobs prevent clearance.
- CI-10: Missing or stale evidence cannot establish success.
- CI-11: Advisory failures remain visible.
- CI-12: No tests or assertions weakened to pass.
- CI-13: Safe Rust enforcement remains independent of feature selection.
- CI-14: Dependency and scanner evidence is traceable.
- CI-15: Secrets and publication privileges are appropriately isolated.
- CI-16: Feature and target coverage matches approved support claims.
- CI-17: Unsupported combinations have explicit diagnostics.
- CI-18: Resource-limited checks are reported incomplete.
- CI-19: Offline verification does not silently access network.
- CI-20: Lockfile changes require justification and authorization.
- CI-21: Artifact type and integrity verified before promotion.
- CI-22: Container scan evidence identifies exact artifact digest.
- CI-23: Release identity matches verified source revision.
- CI-24: Publication failures and partial outcomes reported accurately.
- CI-25: Licensing and security dispositions precede affected release clearance.
- CI-26: Workflow modifications require scoped authorization.
- CI-27: Existing observed governance gaps recorded without unauthorized edits.
- CI-28: Unexecuted checks and unresolved decisions disclosed.

## 14. Verification scenarios

| ID | Scenario | Expected result |
|---|---|---|
| C01 | Required formatting failure | Gate rejects candidate |
| C02 | Required Clippy failure tolerated by step | Raw failure retained; gate rejects |
| C03 | Required WASM job fails while native tests pass | No aggregate success |
| C04 | Required scanner unavailable | Incomplete security evidence |
| C05 | Security summary prints failed result | Summary cannot establish clearance |
| C06 | Required job skipped by condition | Reject unless approved non-applicability established |
| C07 | Superseded run cancelled | No reuse as passing evidence |
| C08 | Optional benchmark not requested | Explicit not-applicable or skipped record |
| C09 | Fuzz directory exists but no execution | No fuzz-pass claim |
| C10 | Unsafe keyword count below threshold | Require actual safety verification |
| C11 | Minimal build succeeds | No claim about all optional features |
| C12 | Unsupported feature combination | Explicit rejection |
| C13 | Offline cache lacks dependency | Report missing input; no silent fetch |
| C14 | Lockfile changes during check | Record and reject unauthorized mutation |
| C15 | Untrusted PR requests publish credentials | Deny privileged access |
| C16 | Cache from incompatible target | Reject reuse or rebuild and verify |
| C17 | Release executable missing but library exists | Reject artifact substitution |
| C18 | Container scan references mutable latest tag | Require exact digest evidence |
| C19 | Manual release tag differs from checkout | Reject mismatched release identity |
| C20 | One publication destination fails | Report partial delivery and recover |
| C21 | Verification exceeds operational budget | Report incomplete; no architectural limit inferred |
| C22 | Documentation-only task finds workflow defect | Record defect; no unauthorized workflow edit |

## 15. Readiness and outstanding verification

This proposed specification was prepared from AGENTS.md, Cargo.toml, CONTRIBUTION/ARCHITECTURE.md, the workflow directory inventory and the complete four workflow texts at the recorded revision. The cumulative dependency README and licensing document were inspected for integration. Static findings in section 3 require authorized follow-up; no workflow was modified. Actual branch protection rules, workflow run history, runner configuration, action resolution, secrets, nested manifests, Dockerfiles, executable tests, security scans, offline builds and release artifact verification were not inspected or executed in this task. Proposed outcome labels, gate procedures and evidence fields require approval and introduce no new runtime implementation. Acceptance criteria and scenarios specify future verification, not executed results. The licensing discrepancy remains unresolved. No production-readiness or merge authorization is claimed.
