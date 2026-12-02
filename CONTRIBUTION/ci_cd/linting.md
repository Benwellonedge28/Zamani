# Zamani Linting Standards

## 1. Document identity

| Property | Value |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/ci_cd/linting.md |
| Authority | AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Current and future crates, targets, features, generated code and lint evidence |

## 2. Purpose and ownership

Linting MUST detect correctness, maintainability, portability and safety risks without changing required semantics. This document owns lint discovery, diagnostic disposition, exception review and lint evidence. Formatting owns style normalization; compilation owns build validity; testing owns behavioral verification; security owns security enforcement; feature management owns supported combinations; CI/CD README owns aggregate gates. MUST, SHOULD and MAY inherit AGENTS.md meanings. Lint clearance does not imply production readiness. This specification grants no authority to modify workflows or unrelated source.

## 3. Repository reconciliation

AGENTS.md sections 64–66 prohibit suppressing legitimate compiler errors and require applicable Clippy and feature-specific checks. The root CI workflow sets RUSTFLAGS to `-D warnings`, installs stable Clippy on ubuntu-latest and runs `cargo clippy --all-targets -- -D warnings -W clippy::pedantic -W clippy::nursery -A clippy::module_name_repetitions`. The step uses `continue-on-error: true`. The aggregate CI gate depends on clippy but explicitly checks only fmt and test results (as recorded in the preceding CI/CD governance inspection). Consequently a green aggregate gate is not sufficient evidence of lint success. Preserve actual step outcomes and seek authorized remediation; do not silently alter the workflow. The existing module-name-repetitions allowance is an observed configuration, not permission to add further suppressions.

Root `clippy.toml` and `.clippy.toml` were not found at the inspected revision. Nested configurations are not ruled out. The configured toolchain channel is 1.97, with clippy installed as a component; CI selects moving stable. Cargo declares edition 2021, rust-version 1.97, no explicit workspace table, and feature-gated LSP and package binaries. The library root declares `#![forbid(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and `#![deny(unused_must_use)]`. These declarations are evidence for that crate root, not proof of all-target compliance. No lint execution was performed.

## 4. Discovery and effective policy

Pin candidate revision and inspect applicable nested AGENTS, manifests, toolchain files, lint configuration, source attributes, build scripts, environment flags, Cargo configuration and workflows. Discover package membership and target kinds from actual manifests and metadata; directories alone do not establish workspace membership. Identify the effective compiler and Clippy lint levels, including command-line ordering, source attributes, Cargo lint tables where supported, dependency lint caps and toolchain-specific lint availability. Record configuration provenance and distinguish existing exceptions from newly proposed ones. Resolve contradictions through governance rather than selecting the least restrictive configuration. Unknown or renamed lints require toolchain-aware diagnosis, not blanket suppression.

## 5. Coverage and command selection

Run the actual applicable CI command and constitutional baseline. The root baseline is `cargo clippy --all-targets -- -D warnings`; the additional CI flags in section 3 must be accounted for. Use `--locked` where compatible with approved lockfile policy; use `--offline` only with prepared inputs and required network isolation. Record any difference from the actual workflow. For configured workspaces use applicable workspace selection; for independent packages select their manifest explicitly. Check supported default, no-default, individual and combined features according to the feature matrix, including `lsp` and `buildsystem` where applicable. `--all-targets` does not enable all features or cover all target triples. `--all-features` is appropriate only for supported combinations. Verify platform-specific code with the corresponding target/toolchain; host build scripts and procedural macros need separate coverage analysis. Record excluded targets, reasons and evidence gaps. Never infer coverage of future domains from a minimal build.

## 6. Execution procedure

1. Record revision, dirty state, authorized write paths, read/check scope and applicable policy.
2. Capture `rustc --version --verbose`, `cargo --version`, `cargo clippy --version`, effective target and toolchain configuration.
3. Resolve the applicable manifest, feature selection, profile, environment and dependency inputs. Use approved isolation for untrusted build scripts and procedural macros.
4. Execute the applicable command; capture stdout, stderr, exit status and diagnostic locations. Machine-readable Cargo diagnostics may supplement, not replace, the actual result.
5. Classify each finding and assign ownership. Correct root causes within authorized scope; preserve unrelated user changes.
6. Review the entire diff, rerun relevant lint checks and execute appropriate semantic regression checks. Report remaining findings and blocked coverage.

`cargo clippy --fix` is a write operation, not a default verification step. Use only with explicit scope and review of every resulting change. Do not use dirty-tree or no-VCS override options merely for convenience. Missing tools, dependencies or unsupported targets are incomplete verification. Offline flags do not sandbox arbitrary subprocesses; enforce network policy separately.

## 7. Diagnostic disposition and semantic preservation

Classify findings as correctness, safety, portability, performance, API, maintainability, style, tool incompatibility or infrastructure failure; preserve original diagnostic identity and severity. Prioritize binding invariants over stylistic suggestions. Validate suggested transformations against ownership, lifetime, error propagation, arithmetic behavior, ordering, determinism, cancellation, resource accounting and public contracts. Do not replace checked arithmetic with unchecked behavior, discard Results, introduce panics, clone unbounded data, change quantum numerical tolerances or weaken validation solely to satisfy a lint. A lint suggestion is not proof of equivalence. If a diagnostic exposes an unrelated defect, report it and obtain authorization before broadening the write scope. No fixed lint-count threshold establishes correctness.

## 8. Exceptions and prohibited suppression

A proposed exception MUST identify exact lint, smallest applicable scope, toolchain, diagnostic, technical reason, owner, approval, alternative verification and review trigger. Prefer fixing the cause. Use supported narrowly scoped `allow` or `expect` mechanisms only where authorized and appropriate to the toolchain; verify that expected diagnostics are actually applicable and review stale exceptions. Existing allowances require reconciliation, not automatic expansion. Prohibit blanket `allow(warnings)`, broad lint caps, removal of forbid attributes, masking exit codes, disabling targets, fake success and weakening assertions to obtain clearance. No exception may override the Safe Rust prohibition or a binding security or semantic invariant. An authorized advisory check remains advisory and must not be represented as a required pass. Generated code is not automatically exempt.

## 9. Generated code and external dependencies

Identify generator-owned files, grammar inputs and reproducible generation commands. Correct generator defects at their authoritative source where required; do not hand-edit generated output merely to pass Clippy. Record any approved generator-specific exception and verify regeneration. Inspect macro-expanded and conditionally compiled code through applicable compiler checks. Dependency lint caps and third-party warnings do not prove dependency safety; refer external findings to dependency review, licensing and security owners. Do not patch vendored code, change lockfiles or replace dependencies without authorization. Preserve provenance, copyright and reproducibility.

## 10. Safety, portability and resources

Enforce Safe Rust across all first-party crates, binaries, tests, examples, build scripts and supported features according to AGENTS.md. A SAFETY comment does not authorize prohibited unsafe Rust. Lint checks supplement, never replace, compiler enforcement and security review. Preserve POCO-REAF and domain-neutral semantics; do not introduce arbitrary universal limits on processors, qubits, memory, tensors, devices, program size or future computing models. Lint execution budgets derive from actual workload and environment; timeout, exhaustion and cancellation are incomplete evidence. Use least privilege, approved tool sources and secret-redacted diagnostics. Avoid external telemetry without authorization. Distinguish local tool configuration from runtime capability or authorization policy.

## 11. Gate, evidence and integration contract

Each record MUST identify requirement, revision, package/manifest, target kind and triple, features, profile, tool versions, effective lint configuration, command, working directory, relevant environment, exit status, diagnostic identifiers and disposition, changed scope, exceptions, regression evidence and limitations. These are procedural fields, not a new runtime schema. Use shared CI outcomes: passed, failed, skipped, cancelled, not executed, inconclusive and not applicable. A tolerated failed step remains failed evidence even when the job reports success. Required lint failure or missing required evidence blocks clearance under approved governance. Stale evidence cannot clear a changed candidate. Preserve original outcomes before any log processing; redaction must not erase material findings. CI consumes gate evidence; feature matrix consumes coverage; security consumes safety findings; Git governance consumes scope and approval; failure resolution owns escalation. Documentation-only work reports actual documentation checks rather than invented Clippy results.

## 12. Acceptance criteria

| ID | Required evidence |
|---|---|
| LINT-A01 | Candidate revision identified. |
| LINT-A02 | Applicable AGENTS and workflows inspected. |
| LINT-A03 | Effective toolchain recorded. |
| LINT-A04 | Manifest and package scope resolved. |
| LINT-A05 | Effective lint levels documented. |
| LINT-A06 | Existing allowances distinguished from proposals. |
| LINT-A07 | Actual CI command reconciled. |
| LINT-A08 | Target kinds and triples recorded. |
| LINT-A09 | Supported feature combinations covered or gaps reported. |
| LINT-A10 | Host-side build code considered. |
| LINT-A11 | Lockfile policy preserved. |
| LINT-A12 | Offline inputs and isolation addressed. |
| LINT-A13 | Original exit status retained. |
| LINT-A14 | Diagnostic identities and dispositions retained. |
| LINT-A15 | Root causes corrected within authorized scope. |
| LINT-A16 | Full diff reviewed for unintended edits. |
| LINT-A17 | Semantic regressions checked or limitations reported. |
| LINT-A18 | Exceptions narrowly scoped and approved. |
| LINT-A19 | Safe Rust invariants preserved. |
| LINT-A20 | Generated source provenance preserved. |
| LINT-A21 | Third-party findings routed to dependency owners. |
| LINT-A22 | No masked failures or fabricated passes. |
| LINT-A23 | No arbitrary architectural capacity ceilings. |
| LINT-A24 | Resource exhaustion classified as incomplete. |
| LINT-A25 | Sensitive diagnostic data protected. |
| LINT-A26 | Evidence bound to exact candidate and configuration. |
| LINT-A27 | Required unresolved findings block clearance. |
| LINT-A28 | Completion report distinguishes lint success from readiness. |

## 13. Verification scenarios

| ID | Scenario | Expected outcome |
|---|---|---|
| LINT-V01 | Clean supported configuration | Record successful command and exact scope. |
| LINT-V02 | Compiler warning under deny policy | Fail required check; diagnose cause. |
| LINT-V03 | Clippy failure tolerated by CI | Retain failed step evidence. |
| LINT-V04 | Aggregate gate green despite failed lint | Do not grant lint clearance. |
| LINT-V05 | Stable differs from configured toolchain | Record both and reconcile. |
| LINT-V06 | Nested lint configuration | Resolve actual effective policy. |
| LINT-V07 | Feature-gated binary omitted | Record gap and check supported feature. |
| LINT-V08 | Unsupported all-features combination | Use approved matrix and explicit rejection. |
| LINT-V09 | Target-specific module | Check appropriate target or report gap. |
| LINT-V10 | Independent crate | Discover manifest and verify separately. |
| LINT-V11 | Suggested fix changes arithmetic semantics | Reject suggestion; preserve contract. |
| LINT-V12 | Unused Result diagnostic | Handle result correctly, not discard blindly. |
| LINT-V13 | Broad warning suppression proposed | Reject and require root-cause review. |
| LINT-V14 | Narrow justified exception | Require approval and alternative evidence. |
| LINT-V15 | Unsafe code with SAFETY comment | Reject under constitutional prohibition. |
| LINT-V16 | Generated parser diagnostic | Route to generator owner and verify regeneration. |
| LINT-V17 | Dependency diagnostic | Route to dependency/security review. |
| LINT-V18 | Offline dependency missing | Block check without silent fetch. |
| LINT-V19 | Auto-fix touches unrelated file | Stop and preserve unrelated edits. |
| LINT-V20 | Timeout or cancellation | Record incomplete verification. |
| LINT-V21 | Prior pass from different revision | Require current candidate evidence. |
| LINT-V22 | Documentation-only assignment | Report only actual document checks. |

## 14. Completion and handoff

Report inspected contracts, exact revision, commands and configurations actually used, diagnostic outcomes, authorized changes, exceptions, coverage gaps and required follow-up. Reviewers verify root-cause resolution, semantic preservation, gate integrity and candidate-specific evidence. The next document, compilation.md, owns compiler/build verification and consumes lint coverage without equating lint success with successful compilation across all targets. No workflow or source change is authorized by this document alone.

## 15. Limitations and approval

This draft is based on static inspection of AGENTS.md, ci.yml, rust-toolchain.toml, src/lib.rs and Cargo.toml at the stated revision, root Clippy configuration lookups and the preceding cumulative CI/CD governance and formatting contracts. Neither root Clippy configuration filename was found. Nested configurations, all source attributes, target-specific code, workflow execution history and branch protections were not exhaustively inspected. No Clippy, compilation, security scanning or executable tests were performed. Proposed evidence fields, exception procedures and gate remediation require approval. No existing lint configuration, workflow, source or constitutional requirement is changed.
