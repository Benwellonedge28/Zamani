# Zamani CI/CD Feature Matrix Verification

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/feature_matrix.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Configuration coverage, matrix planning, execution and evidence |

## 2. Purpose and ownership

The matrix MUST establish which configurations have been verified, which remain unverified and why. `../dependencies/feature_management.md` owns feature semantics, activation and compatibility contracts; this file owns their verification. `compilation.md`, `testing.md`, `linting.md`, `security_checks.md` and `formatting.md` own their respective check procedures. The CI/CD README owns aggregate enforcement. Component owners define supported configurations; governance authorizes changes and exclusions. Compatibility documents own compatibility claims. This file neither introduces features nor grants authorization to modify workflows, execute external workloads or publish artifacts. POCO-REAF requires extensibility without assuming that every declared feature or target is implemented.

## 3. Repository reconciliation

AGENTS.md sections 65–66 require applicable verification, deliberate defaults, feature-specific tests and explicit rejection of unsupported combinations. Root Cargo.toml is a package manifest with no explicit workspace table. It declares edition 2021, Rust 1.97, default=[], lsp=[], buildsystem=[], full=[] and omniversal=[]. The `zamani-lsp` binary requires lsp; `zamani-pkg` requires buildsystem. Empty feature lists do not establish absence of conditional source behavior. The docs.rs metadata requests all features, not proof that they build. The toolchain file specifies 1.97, whereas workflows select moving channels.

| Workflow | Observed matrix | Limitation |
|---|---|---|
| ci.yml | Linux/macOS/Windows × stable/beta/nightly, excluding Windows nightly; default builds/tests; separate WASM library build | Eight OS/channel rows; no explicit feature combination matrix; exclusion comment cites flakiness, not evidence of permanent incompatibility. |
| docker.yml | Compiler, LSP and buildsystem images; separate release builds for gated binaries | Separate compilation does not establish combined feature behavior; default release tests do not demonstrate feature-specific tests. |
| release.yml | x86_64 and aarch64 Linux GNU, x86_64 and aarch64 macOS, x86_64 Windows MSVC | Build matrix does not establish native execution on every target or all features. |
| security.yml | cargo-deny all-features; CodeQL default release build | All-features dependency analysis is not all-feature execution evidence; several failures are tolerated. |

CI aggregate gate explicitly checks fmt and test but not every dependency result. These are static observations, not successful execution evidence. Do not change existing exclusions or requirements without authorization. Actual path is CONTRIBUTION, not the illustrative CONTRIBUTING spelling.

## 4. Matrix identity and dimensions

Each row MUST identify source revision, manifest/package identity, resolved dependency graph and lockfile digest, requested features, effective features by package and compilation context, default-feature mode, host triple, target triple, OS/runner image, exact toolchain and component versions, profile, compiler flags, check kind, environment policy, capability predicates, fixture identity, and expected outcome. Record simulator versus physical hardware, provider/driver/firmware/calibration identity when relevant, and permitted network access. Distinguish Cargo features from language constructs, runtime settings, resource quantities and authorization grants. Use extensible identifiers and canonical serialization with explicit schema version; no closed architecture enumeration. Canonical row identity MUST include all material inputs; normalize unordered sets without changing ordered arguments. Reject ambiguous duplicate identifiers and preserve provenance. Do not encode secrets into identifiers.

## 5. Coverage obligations

Derive obligations from approved support contracts, changed files, dependency changes, public interfaces, security invariants and release claims. Cover default, no-default, each supported individual feature, required-feature binaries, documented interactions, aggregate features, relevant target-specific dependencies and supported profiles. Exercise supported combined configurations and explicitly rejected configurations; negative tests MUST establish the intended diagnostic or rejection, not accept arbitrary failure. All-features is applicable only when the contract supports that combination; otherwise record why and verify required compatible subsets. Do not equate all-targets with all platform triples. Documentation, build scripts, proc macros, examples, tests and benchmarks require applicable checks. Verify actual workspace membership before workspace flags. Coverage of a configuration requires its designated checks, not merely another row with overlapping features. Mandatory safety/security checks cannot be sampled away.

## 6. Scalable matrix construction

Inventory manifests and approved capability contracts; resolve prerequisites and incompatibilities; derive mandatory obligations; construct candidate rows lazily; select rows satisfying obligations; validate coverage; partition into executable batches; persist the plan and execute. Use exhaustive combinations when required and feasible; otherwise use justified interaction coverage, risk-based selection and equivalence classes only where approved contracts permit. Pairwise coverage does not prove higher-order interactions. Record uncovered obligations and rationale. Deterministic ordering and tie-breaking MUST be defined for identical inputs. Avoid materializing unbounded Cartesian products. Resource budgets are invocation policies supplied by authorized configuration and runner capability, not language limits. If budgets prevent mandatory coverage, report incomplete/blocked and retain resumable work; never silently truncate. Shard by stable row identity, preserve exact coverage across shards and deduplicate only identical obligations with equivalent evidence. Future dimensions MUST be addable without changing existing feature meaning.

## 7. Effective feature resolution

Inspect actual Cargo resolution using `cargo metadata --locked --format-version 1` with appropriate feature/manifest options and `cargo tree --locked -e features` with appropriate target/feature options. Record tool limitations: metadata platform filtering and tree target selection do not alone prove the exact compiler invocation. Capture actual build evidence for host/build/dev and target dependency contexts, resolver behavior and feature unification. Separate requested from effective features; detect unexpected defaults, dependency forwarding, optional dependencies and target-specific activation. Compare affected graphs across rows. A combined workspace build can unify features and mask isolated-package failures; verify isolated configurations where required. Never edit manifests or lockfiles merely to make a verification row pass. Treat unavailable resolution inputs as blocked. Dependency licensing and unsafe exposure review apply to affected effective graphs.

## 8. Execution contract and command examples

The following are candidate root-package commands derived from the inspected manifest; they are not execution results or authorization to run them. Reconcile with current workflow and approved support contracts before use. Execute in isolated, revision-bound worktrees with approved toolchain, lockfile and network policy.

```sh
cargo check --locked --all-targets
cargo check --locked --no-default-features --all-targets
cargo check --locked --features lsp --bin zamani-lsp
cargo check --locked --features buildsystem --bin zamani-pkg
cargo test --locked --features lsp
cargo test --locked --features buildsystem
cargo check --locked --features lsp,buildsystem --all-targets
cargo build --locked --release --target wasm32-unknown-unknown --lib
```

The combined row is a candidate requiring support-contract reconciliation. For full and omniversal derive individual and interaction obligations; do not assume readiness. Use `--all-features` only for applicable supported or explicitly designated negative checks. Apply Clippy, tests, security scans, docs and release builds according to row obligations. Record command arguments, working directory, environment identity, exit status and actual executed checks. `--locked` is not offline; use approved offline inputs and `--frozen` when appropriate. Do not execute untrusted build scripts or macros with privileged credentials. Preserve failures across pipelines and log collection.

## 9. Target and capability verification

Separate host compilation, cross-compilation, linking, emulation, simulation and native execution evidence. A target triple does not establish physical device availability. Classical, quantum, HDL, hybrid, distributed, AI, embedded and accelerator contracts determine required capabilities and reference checks. Hardware-dependent rows MUST record discovered capabilities and approved access, not hardcoded device counts or identifiers. Unsupported capability requests must fail explicitly. Simulator success cannot substitute for required hardware validation; hardware absence is blocked or approved not-applicable according to the obligation. Do not infer future target support from a successful generic build. Record ABI, driver, firmware and numerical tolerance assumptions where material. Keep resource budgets separate from architectural capacity.

## 10. Scheduling, isolation and caching

Use authorized runner capabilities, workload cost, dependency ordering and configured concurrency budgets to schedule rows. Mandatory obligations must survive cancellation, runner loss and partial batches. Cache keys MUST bind material build inputs, including toolchain, host/target, features, profile, flags, lockfile and relevant environment; cache reuse must not substitute for verification. Separate trusted and untrusted contexts and prevent cross-row artifact contamination. Do not expose credentials to pull-request code. Retries require recorded causes and original outcomes; a later pass does not erase an unexplained failure. Timeouts and resource exhaustion are incomplete outcomes, not successful checks. Record actual runner identity and avoid assuming moving labels are reproducible. Use authorized offline caches without silent network fallback.

## 11. Outcome and gate semantics

Use the CI/CD README outcome vocabulary and retain raw tool status. Distinguish successful execution, expected rejection, unexpected failure, blocked, cancelled, skipped, not executed and approved not-applicable. A negative row passes only when the intended rejection is observed. Required rows MUST satisfy every required check before aggregate acceptance. Missing, stale, mismatched or malformed evidence blocks acceptance. Advisory rows must be identified before execution and cannot satisfy mandatory obligations. Exclusions require owner, scope, reason, evidence, approval and review trigger; the Windows nightly exclusion is an observed configuration, not a newly approved exemption. Do not use continue-on-error, unconditional success, omitted matrix rows or reduced feature sets to disguise mandatory failures. Preserve existing required checks until authorized reconciliation. Release eligibility requires evidence for the exact published configuration.

## 12. Evidence and integration contract

Persist plan identity/schema, source revision, support-contract revision, inventory digest, row identities, obligation-to-row mapping, exclusions, effective feature graphs, environment and tool identities, commands, outcomes, timestamps, artifact digests, diagnostic references, uncovered obligations and approval references. Redact secrets and retain evidence under authorized access/retention policy. Evidence must be independently attributable to the row and revision; aggregate summaries must reconcile with underlying results. On changed manifests, lockfiles, toolchains, support contracts, security policy or relevant environment, invalidate affected evidence and replan. Integrate dependency review, compatibility, compilation, testing, security and release documents through their owned contracts rather than duplicate schemas. Report exact coverage numerator and denominator for each obligation class, with unknown inventory explicitly identified. No universal percentage establishes production readiness.

## 13. Acceptance criteria

1. Plan identifies exact source and support-contract revisions.
2. Package inventory is derived from actual manifests.
3. Workspace flags require verified membership.
4. Requested and effective features are separately recorded.
5. Default and no-default obligations are reconciled.
6. Every supported individual feature has designated checks.
7. Required-feature binaries have explicit rows.
8. Required interactions and aggregates are covered.
9. Unsupported combinations have explicit rejection evidence.
10. All-features is not presumed valid.
11. Host and target identities are separate.
12. Toolchain versions are exact, not only channel labels.
13. Profiles and material flags are recorded.
14. Hardware and simulator evidence are distinct.
15. Mandatory obligations map to executable rows.
16. Sampling rationale and uncovered interactions are recorded.
17. Identical inputs produce deterministic plan ordering.
18. Budget exhaustion preserves incomplete status.
19. Shards reconcile without lost or duplicated obligations.
20. Cache identity includes material configuration inputs.
21. Dependency resolution is revision-bound and reviewed.
22. Offline policy prevents unauthorized network fallback.
23. Every required check retains raw outcome evidence.
24. Negative tests verify intended rejection.
25. Exclusions have explicit authorization and review triggers.
26. Aggregate gates reject missing or failed mandatory evidence.
27. Release claims match exact verified configurations.
28. No arbitrary architecture limits, safety weakening or unauthorized changes are introduced.

## 14. Verification scenarios

| ID | Scenario | Expected result |
|---|---|---|
| FM-01 | Empty default set | Default and no-default obligations reconciled without assuming identical behavior. |
| FM-02 | LSP required feature omitted | Expected target eligibility/rejection checked against contract. |
| FM-03 | LSP enabled | Binary and designated tests independently verified. |
| FM-04 | Buildsystem enabled | Package binary and designated tests independently verified. |
| FM-05 | Combined features | Supported interaction verified or explicit rejection tested. |
| FM-06 | Aspirational aggregate declared | No readiness claim without evidence. |
| FM-07 | Incompatible all-features | Approved subsets and rejection obligations retained. |
| FM-08 | Transitive default unexpectedly enabled | Effective graph discrepancy detected. |
| FM-09 | Workspace unification masks isolated failure | Isolated row exposes failure. |
| FM-10 | Moving stable channel changes | Exact version changes invalidate affected evidence. |
| FM-11 | Windows nightly excluded | Exclusion recorded and reviewed, not silently counted as pass. |
| FM-12 | WASM cross-build succeeds | Compilation evidence only; no native execution claim. |
| FM-13 | QPU unavailable | Required physical verification blocked; simulator evidence separate. |
| FM-14 | New capability dimension | Planner accepts extension without changing existing semantics. |
| FM-15 | Matrix exceeds invocation budget | Resumable incomplete plan; mandatory obligations retained. |
| FM-16 | Shard cancelled | Aggregate remains incomplete until required evidence exists. |
| FM-17 | Cache from different features | Cache rejected or isolated. |
| FM-18 | Offline dependency missing | Blocked without unauthorized fetch. |
| FM-19 | Negative test fails for unrelated reason | Unexpected failure, not expected rejection. |
| FM-20 | Required Clippy row tolerated by workflow | Aggregate acceptance blocked by actual outcome. |
| FM-21 | Release artifact differs from verified row | Publication eligibility rejected. |
| FM-22 | Lockfile or support contract changes | Affected evidence invalidated and matrix replanned. |

## 15. Limitations and unresolved decisions

Static inspection covered AGENTS.md, root manifest/toolchain and relevant sections of all four workflows at the recorded revision, plus preceding archive contracts. Nested manifests, cfg expressions, full feature support contracts, branch protection, runner inventory and historical results were not exhaustively audited. No Cargo commands, matrix jobs, hardware tests or security scans were executed. Exact supported combinations, approved exclusions, interaction coverage strategy, evidence schema and workflow remediation require owner reconciliation and authorization. Existing workflow weaknesses remain unresolved. This draft changes no repository code, configuration or workflow and authorizes no publication. Acceptance criteria and scenarios are proposed verification contracts, not passed tests.
