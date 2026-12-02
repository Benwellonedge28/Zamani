# Zamani Cargo Manifests

## 1. Document identity

| Property | Description |
|---|---|
| Repository | Benwellonedge28/Zamani |
| Path | CONTRIBUTION/dependencies/cargo_manifests.md |
| Authority | Root AGENTS.md and approved subordinate contracts |
| Status | Proposed normative specification; approval required |
| Repository baseline | 86953f4af2459c3a3ebc598397e77fa47938c9af |
| Scope | Cargo package, workspace and build configuration governance |

## 2. Purpose and ownership

Cargo manifests MUST accurately express the buildable package graph and authorized compilation configuration. This document owns manifest structure, change procedures, target declarations, membership, inheritance and validation. Dependency selection and review own eligibility; feature_management.md owns feature semantics and matrices; lockfiles.md owns resolution records; licensing.md owns license obligations. Component owners retain source and semantic contracts. Governance owns authorization. Cargo configuration is not Zamani language semantics, Danga package semantics, canonical IR or a hardware capability registry. Safe Rust and POCO-REAF remain binding. No manifest change is authorized by this document alone.

## 3. Repository reconciliation

The retrieved root Cargo.toml declares package `zamani` version `0.1.0`, edition `2021`, rust-version `1.97`, license `Apache-2.0 OR MIT`, library `zamani_compiler` at `src/lib.rs`, and binaries `zamani`, `zamani-lsp`, `zamani-pkg`. The latter two require `lsp` and `buildsystem` respectively. Default features are empty; `lsp`, `buildsystem`, `full`, and `omniversal` currently have empty activation lists. Documentation metadata requests all features. The manifest declares a `compiler_bench` benchmark with harness disabled, explicit dev and release profiles, ordinary dependencies and `pretty_assertions` as a dev dependency. No explicit workspace table appears. Cargo.lock records format version 3. These are observations, not claims of successful compilation, full feature implementation or current resolution. The preceding inspection found no `crates/danga/Cargo.toml` at this revision; do not infer membership or create it in this documentation task. The actual CONTRIBUTION directory takes precedence over illustrative CONTRIBUTING paths in the architecture document.

## 4. Discovery and authority

Before changing a manifest, identify the exact revision, applicable AGENTS.md chain, package root, parent workspace if any, relevant Cargo configuration, toolchain files, lockfile owner, source overrides, target declarations and consumers. Inspect nested manifests and workspace membership rules, including excludes and implicit membership where applicable. Directory names alone are insufficient. Resolve ambiguity with Cargo metadata using the authorized toolchain and explicit manifest path. Distinguish declared membership, effective membership and intended future membership. Record discrepancies and stop affected changes until resolved. Do not rewrite existing manifests to match illustrative directory trees.

## 5. Package metadata and identity

Package names, versions, edition, rust-version, license, repository, readme, publishing settings and other metadata MUST describe the actual package and approved release policy. Distinguish package name, Rust crate name, binary name and language-level package identity. Renaming or changing library target identity requires consumer impact review. Version changes require compatibility and release authorization; edition or minimum Rust changes require toolchain and target evidence. Inherited metadata must resolve from an actual workspace declaration. Do not invent authors, publication status, URLs or license grants. Private packages require explicit publication policy; do not publish as a validation step. Existing metadata defects must be reported separately rather than silently corrected in unrelated work.

## 6. Workspace architecture

Introduce or modify workspace membership only under approved architectural decisions. Document members, exclusions, default members, resolver selection, shared metadata, dependency inheritance, profiles and lockfile ownership. Account for root package versus virtual workspace differences and Cargo's actual membership rules. Inspect effective metadata after changes. Workspace inheritance must not hide dependency ownership or force unrelated components to adopt unsupported targets. Centralize genuinely shared configuration when justified, not merely to reduce line count. Preserve independent buildability where contracted. Resolver changes require feature-unification and host/target graph comparison. Do not assume a workspace migration is required for Danga or any future crate. Cross-workspace path dependencies require explicit ownership and distribution analysis.

## 7. Dependency declarations

Every declaration MUST identify its consuming owner, dependency kind, source, version requirement, features, default-feature policy and applicable target predicate. Use ordinary dependencies for runtime/library needs, build dependencies for host build needs, and dev dependencies for tests/examples/benchmarks as appropriate; justify exceptions. A proc macro executes on the host even when its output targets another architecture. Renamed dependencies must remain traceable to actual package identity. Use optional dependencies only with documented activation. Review transitive and feature effects even for a single-line change. Do not widen version requirements, introduce prereleases, pin exact versions, switch sources or duplicate versions without evidence and authorization. Preserve existing dependencies unless the scoped change requires otherwise. Avoid public dependency type exposure that unnecessarily couples consumers to implementation choices.

## 8. Source identity and supply chain

Registry, git, path, patch and source replacement declarations MUST be reviewed against dependency selection and review requirements. Record approved origin, immutable revision or integrity evidence as applicable, distribution implications and offline availability. A git branch or tag alone is not immutable provenance. Path dependencies must resolve within the intended build/distribution environment; machine-specific absolute paths must not become portable contracts. Inspect effective Cargo configuration for source replacement and registry overrides, including environment influence. Never embed credentials in manifests or committed configuration. Patches must document scope, reason, upstream relationship and retirement conditions. Do not introduce unapproved network access or execute untrusted build scripts or macros during inspection. Safe Rust exposure must be assessed across third-party and native boundaries; wrappers do not waive constitutional restrictions.

## 9. Targets, features and portability

Declare library, binary, example, test and benchmark targets according to actual source ownership and Cargo discovery behavior. Explicit target paths must exist in the candidate revision or be part of the same authorized change. Review auto-discovery settings to avoid accidental targets. Required features must reference valid feature names and reflect actual functionality; an empty feature list is not proof of implementation. Target-specific dependencies must use justified Cargo target predicates; do not use feature cfg expressions as target dependency selectors. Distinguish build host from compilation target and runtime device. Test cross-compilation and actual execution separately where required. Do not hardcode a closed universal list of CPUs, accelerators, qubits or future platforms. Cargo target configuration is a build concern, not a replacement for runtime capability negotiation.

## 10. Profiles, toolchains and build configuration

Changes to optimization, LTO, codegen units, debug information, stripping, overflow checks, panic strategy or incremental settings require correctness, diagnostics, resource and performance review. Respect Cargo's profile ownership rules; workspace profiles belong at the workspace root. Do not weaken checks or change panic behavior merely to make tests pass. Preserve existing profile values absent authorized evidence. Record toolchain identity and compatibility with declared rust-version; a declaration alone is not proof of minimum-version support. Review build scripts, native linkage, linker flags, generated artifacts and environment variables for reproducibility, security and portability. Build configuration must not encode arbitrary architectural resource ceilings. Operational budgets must be configurable and exhaustion explicit. Do not assume release builds are deterministic or safe merely because optimization is enabled.

## 11. Change procedure and integration

1. Establish revision, authority, package ownership and intended outcome.
2. Capture baseline manifest, effective graph, features, targets, lockfile and relevant configuration without mutating the repository.
3. Identify the minimal authorized change and affected consumers; document alternatives and compatibility impacts.
4. Complete dependency, security, licensing and architecture review as applicable.
5. Apply only approved manifest changes; coordinate source changes and lockfile updates through their owners.
6. Validate syntax, effective membership, dependency graph, target discovery, features and toolchain constraints.
7. Run scoped build and test matrices in approved isolated environments; record failures and unavailable configurations.
8. Compare candidate and baseline graph, lockfile and artifact effects; obtain review before publication or merge.
9. Preserve evidence and rollback instructions. If baseline changes, reconcile before approval.

A documentation-only assignment stops before step 5. No incidental manifest normalization, lockfile regeneration, dependency update or workspace restructuring is permitted. Rollback must restore the coordinated configuration and source state, not merely one manifest if other contracts changed.

## 12. Verification and failure handling

Use commands appropriate to the actual package and toolchain. Examples include `cargo metadata --locked --format-version 1 --manifest-path Cargo.toml`, `cargo tree --locked --manifest-path Cargo.toml`, `cargo check --locked --manifest-path Cargo.toml`, and `cargo test --locked --manifest-path Cargo.toml`. Add explicit package, target and feature arguments where relevant; use workspace flags only for established workspaces. Use `--offline` or `--frozen` where required and verified local inputs are available. Metadata without dependencies is useful for discovery but cannot prove the resolved graph. Commands may access network or execute dependency code; enforce approved isolation and network policy before invocation. Record command, revision, toolchain, configuration, result, output reference and limitations. Distinguish syntax errors, resolution conflicts, missing inputs, unsupported targets, feature conflicts, toolchain mismatch, security failures and resource exhaustion. Do not regenerate lockfiles, fetch secretly, disable features or weaken tests to hide failure. Incomplete checks are not passes.

## 13. Acceptance criteria

A manifest change is eligible for review only when applicable criteria are evidenced:

- AC-01: Exact revision and applicable authority recorded.
- AC-02: Actual package and workspace ownership established.
- AC-03: Manifest parses with approved Cargo toolchain.
- AC-04: Effective membership matches authorized architecture.
- AC-05: Package, crate and binary identities remain consistent or migration is approved.
- AC-06: Metadata is accurate and inheritance resolves.
- AC-07: Edition and rust-version changes are justified and tested.
- AC-08: Dependency kinds match actual execution stages.
- AC-09: Dependency sources and integrity references are traceable.
- AC-10: Version requirements and duplication are justified.
- AC-11: Direct and transitive graph changes are reviewed.
- AC-12: Feature activation and defaults are documented.
- AC-13: Required-feature references resolve.
- AC-14: Target paths and discovery match intended ownership.
- AC-15: Host and target dependency distinctions are verified.
- AC-16: Target predicates are valid and portable within declared scope.
- AC-17: Profile changes preserve correctness and diagnostics.
- AC-18: Source overrides and patches are authorized.
- AC-19: No credentials or machine-specific assumptions are introduced.
- AC-20: Safe Rust and native exposure review is complete for affected scope.
- AC-21: Licensing and distribution obligations are reviewed.
- AC-22: Offline prerequisites and verification results are recorded.
- AC-23: Lockfile changes are coordinated and justified.
- AC-24: Relevant build and test matrices are evidenced.
- AC-25: No arbitrary architectural capacity limits are introduced.
- AC-26: Compatibility and rollback obligations are documented.
- AC-27: Unrelated files and configuration remain unchanged.
- AC-28: Unverified scope and blockers are explicitly reported; no unsupported readiness claim is made.

## 14. Verification scenarios

| Scenario | Expected evidence or outcome |
|---|---|
| Existing root package without workspace table | Package configuration identified without invented membership |
| Directory under crates without manifest | Not represented as a registered package |
| Proposed workspace conversion | Authorized membership, resolver and graph comparison |
| Excluded or implicitly included member | Effective membership verified against metadata |
| Missing inherited metadata | Explicit validation failure |
| Renamed dependency | Actual package identity remains traceable |
| Optional dependency activation | Intended graph and feature evidence |
| Empty feature declaration | No unsupported implementation claim |
| Invalid required feature | Validation failure |
| Missing target path | Build readiness blocked |
| Host procedural macro with cross target | Host execution and target output separately reviewed |
| Target-specific native dependency | Target availability and security evidence |
| Unapproved registry override | Change blocked and escalated |
| Mutable git source | Provenance deficiency identified |
| Machine-specific path | Portability failure recorded |
| Changed resolver | Feature-unification delta reviewed |
| Changed panic or overflow behavior | Semantic and regression evidence required |
| Missing offline input | Explicit blocked result without silent fetch |
| Stale lockfile under locked command | Failure recorded; no unauthorized regeneration |
| Unsupported minimum toolchain | Compatibility failure recorded |
| Cancellation or exhausted budget | Incomplete result, never pass |
| Documentation-only task | Manifest and lockfile bytes remain unchanged |

## 15. Evidence, limitations and approval

This proposed specification is based on retrieved AGENTS.md, root Cargo.toml, Cargo.lock and CONTRIBUTION/ARCHITECTURE.md at the stated revision, the preceding Danga manifest lookup, and the existing dependency governance drafts. It does not assert an exhaustive inventory of nested manifests, effective Cargo configuration, current dependency resolution, successful builds, security, licensing or target support. No Cargo commands, dependency source audits, cross-compilation, offline builds or benchmarks were executed for this documentation task. Proposed procedural records and acceptance criteria require approval; no new runtime schema, toolchain policy, workspace, feature, dependency or profile is created. Subsequent implementation must resolve relevant evidence gaps without weakening AGENTS.md. Refer to dependency_selection.md, dependency_review.md, feature_management.md, lockfiles.md and licensing.md for their respective canonical procedures. Preserve prior documents and report any discovered conflict through governance rather than silently editing them.
